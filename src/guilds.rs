//! The servers the bot is in, as the gateway describes them, and the `guilds`
//! table that follows them.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use anyhow::Result;
use sqlx::PgPool;
use twilight_model::channel::ChannelType;
use twilight_model::gateway::event::Event;
use twilight_model::gateway::payload::incoming::GuildCreate;
use twilight_model::guild::{Guild as ApiGuild, Permissions, Role};
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, GuildMarker, RoleMarker, UserMarker},
};

use crate::db;

/// Where a role stands: higher positions win, and between equal ones the older.
type Rank = (i64, Reverse<Id<RoleMarker>>);

#[derive(Clone, Copy, Debug)]
struct RoleInfo {
    permissions: Permissions,
    rank: Rank,
}

impl From<&Role> for RoleInfo {
    fn from(role: &Role) -> Self {
        Self {
            permissions: role.permissions,
            rank: (role.position, Reverse(role.id)),
        }
    }
}

/// What the handlers need to know about a server.
#[derive(Clone, Debug, Default)]
pub struct Guild {
    /// None until the server's data arrives, which an outage can delay.
    pub name: Option<String>,
    available: bool,
    owner: Option<Id<UserMarker>>,
    roles: HashMap<Id<RoleMarker>, RoleInfo>,
    channels: HashMap<Id<ChannelMarker>, ChannelType>,
    /// The bot's own roles there.
    my_roles: Vec<Id<RoleMarker>>,
}

impl Guild {
    fn from_api(guild: &ApiGuild, me: Id<UserMarker>) -> Self {
        Self {
            name: Some(guild.name.clone()),
            available: true,
            owner: Some(guild.owner_id),
            roles: guild.roles.iter().map(|r| (r.id, r.into())).collect(),
            channels: guild.channels.iter().map(|c| (c.id, c.kind)).collect(),
            my_roles: guild
                .members
                .iter()
                .find(|member| member.user.id == me)
                .map(|member| member.roles.clone())
                .unwrap_or_default(),
        }
    }

    pub fn channel_type(&self, id: Id<ChannelMarker>) -> Option<ChannelType> {
        self.channels.get(&id).copied()
    }

    pub fn has_role(&self, id: Id<RoleMarker>) -> bool {
        self.roles.contains_key(&id)
    }

    /// Whether the bot can hand out a role: only those below its highest.
    pub fn can_grant(&self, id: Id<RoleMarker>) -> bool {
        let top = self
            .my_roles
            .iter()
            .filter_map(|id| self.roles.get(id))
            .map(|role| role.rank)
            .max();
        match (self.roles.get(&id), top) {
            (Some(role), Some(top)) => role.rank < top,
            _ => false,
        }
    }

    /// Whether the bot holds a permission server-wide, `me` being the bot.
    pub fn allows(&self, me: Id<UserMarker>, id: Id<GuildMarker>, wanted: Permissions) -> bool {
        if self.owner == Some(me) {
            return true;
        }
        // The @everyone role shares the server's id.
        let everyone = id.cast();
        let held = self
            .my_roles
            .iter()
            .chain([&everyone])
            .filter_map(|id| self.roles.get(id))
            .fold(Permissions::empty(), |held, role| held | role.permissions);
        grants(held, wanted)
    }
}

/// Administrators hold every permission.
pub fn grants(held: Permissions, wanted: Permissions) -> bool {
    held.contains(Permissions::ADMINISTRATOR) || held.contains(wanted)
}

/// A change in which servers the bot is in, to be stored.
#[derive(Debug, PartialEq, Eq)]
pub enum Membership {
    Joined(Id<GuildMarker>, String),
    Left(Id<GuildMarker>),
}

/// Every server the bot is in, kept current from gateway events.
pub struct Guilds {
    me: Id<UserMarker>,
    known: Mutex<HashMap<Id<GuildMarker>, Guild>>,
}

impl Guilds {
    pub fn new(me: Id<UserMarker>) -> Self {
        Self {
            me,
            known: Mutex::default(),
        }
    }

    fn known(&self) -> MutexGuard<'_, HashMap<Id<GuildMarker>, Guild>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn get(&self, id: Id<GuildMarker>) -> Option<Guild> {
        self.known().get(&id).cloned()
    }

    pub fn len(&self) -> usize {
        self.known().len()
    }

    pub fn is_empty(&self) -> bool {
        self.known().is_empty()
    }

    /// Records a server the bot is in whose data has yet to arrive.
    pub fn expect(&self, id: Id<GuildMarker>) {
        self.known().entry(id).or_default().available = false;
    }

    /// Applies a gateway event, telling when the bot joined or left a server.
    /// Servers going down and coming back count as neither.
    pub fn update(&self, event: &Event) -> Option<Membership> {
        let mut known = self.known();
        match event {
            Event::GuildCreate(created) => match &**created {
                GuildCreate::Available(guild) => {
                    let old = known.insert(guild.id, Guild::from_api(guild, self.me));
                    if old.is_none() {
                        return Some(Membership::Joined(guild.id, guild.name.clone()));
                    }
                }
                GuildCreate::Unavailable(guild) => {
                    known.entry(guild.id).or_default().available = false;
                }
            },
            Event::GuildDelete(deleted) if deleted.unavailable == Some(true) => {
                if let Some(guild) = known.get_mut(&deleted.id) {
                    guild.available = false;
                }
            }
            Event::GuildDelete(deleted) => {
                if known.remove(&deleted.id).is_some() {
                    return Some(Membership::Left(deleted.id));
                }
            }
            Event::GuildUpdate(updated) => {
                if let Some(guild) = known.get_mut(&updated.id) {
                    guild.name = Some(updated.name.clone());
                    guild.owner = Some(updated.owner_id);
                    guild.roles = updated.roles.iter().map(|r| (r.id, r.into())).collect();
                }
            }
            Event::RoleCreate(created) => {
                if let Some(guild) = known.get_mut(&created.guild_id) {
                    guild.roles.insert(created.role.id, (&created.role).into());
                }
            }
            Event::RoleUpdate(updated) => {
                if let Some(guild) = known.get_mut(&updated.guild_id) {
                    guild.roles.insert(updated.role.id, (&updated.role).into());
                }
            }
            Event::RoleDelete(deleted) => {
                if let Some(guild) = known.get_mut(&deleted.guild_id) {
                    guild.roles.remove(&deleted.role_id);
                }
            }
            Event::MemberUpdate(updated) if updated.user.id == self.me => {
                if let Some(guild) = known.get_mut(&updated.guild_id) {
                    guild.my_roles.clone_from(&updated.roles);
                }
            }
            Event::ChannelCreate(created) => {
                if let Some(guild) = created.guild_id.and_then(|id| known.get_mut(&id)) {
                    guild.channels.insert(created.id, created.kind);
                }
            }
            Event::ChannelUpdate(updated) => {
                if let Some(guild) = updated.guild_id.and_then(|id| known.get_mut(&id)) {
                    guild.channels.insert(updated.id, updated.kind);
                }
            }
            Event::ChannelDelete(deleted) => {
                if let Some(guild) = deleted.guild_id.and_then(|id| known.get_mut(&id)) {
                    guild.channels.remove(&deleted.id);
                }
            }
            _ => {}
        }
        None
    }

    /// Makes the `guilds` table match the servers the bot is actually in, to
    /// catch anything that happened while the bot was offline. PRIVACY.md
    /// promises a server's records go away when it removes the bot.
    ///
    /// Safe because the bot runs as a single unsharded process: at ready it
    /// knows every server it is in, so anything else really is gone.
    pub async fn reconcile(&self, db: &PgPool) -> Result<()> {
        let known = |id| self.known().contains_key(&id);
        let snapshot = self.known().clone();
        for (id, guild) in &snapshot {
            // Storing a server in the middle of an outage would blank the name
            // we already have. It is not gone, so the sweep below leaves its
            // records alone either way.
            if let (true, Some(name)) = (guild.available && known(*id), &guild.name) {
                db::upsert_guild(db, *id, name).await?;
            }
        }
        for stored in db::list_guild_ids(db).await? {
            // Asked anew every time: the bot can join a server meanwhile.
            if !known(stored) {
                db::delete_guild(db, stored).await?;
            }
        }
        Ok(())
    }
}
