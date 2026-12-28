//! What every handler works with: the bot's connections and what it knows about
//! the servers it is in.

use std::sync::Arc;

use anyhow::{Context as _, Result, bail};
use sqlx::PgPool;
use twilight_http::Client;
use twilight_model::channel::ChannelType;
use twilight_model::guild::Permissions;
use twilight_model::id::{
    Id,
    marker::{ApplicationMarker, ChannelMarker, GuildMarker, UserMarker},
};
use twilight_model::user::User;

use crate::discord::{call, refused};
use crate::guilds::{Guild, Guilds};
use crate::site_card::SiteCards;

pub struct Bot {
    pub discord: Client,
    pub db: PgPool,
    pub guilds: Guilds,
    pub cards: SiteCards,
    /// For everything that is not Discord.
    pub web: reqwest::Client,
    pub me: Id<UserMarker>,
    pub application: Id<ApplicationMarker>,
}

pub type Ctx = Arc<Bot>;

impl Bot {
    pub fn guild(&self, id: Id<GuildMarker>) -> Result<Guild> {
        self.guilds
            .get(id)
            .with_context(|| format!("The bot is not in guild {id}."))
    }

    /// Whether the bot itself holds a permission server-wide.
    pub fn allowed(&self, guild_id: Id<GuildMarker>, guild: &Guild, wanted: Permissions) -> bool {
        guild.allows(self.me, guild_id, wanted)
    }

    pub async fn user(&self, id: Id<UserMarker>) -> Result<User> {
        Ok(call(|| self.discord.user(id)).await?.model().await?)
    }

    /// Whether the channel exists and is of a kind that can be posted to. That
    /// says nothing about permissions: a send can still fail, and callers have
    /// to handle that separately.
    pub async fn is_sendable(
        &self,
        guild_id: Id<GuildMarker>,
        channel_id: Id<ChannelMarker>,
    ) -> Result<bool> {
        if let Some(kind) = self.guild(guild_id)?.channel_type(channel_id) {
            return Ok(is_text(kind));
        }
        match call(|| self.discord.channel(channel_id)).await {
            Ok(response) => {
                let channel = response.model().await?;
                if channel.guild_id != Some(guild_id) {
                    bail!("Channel {channel_id} does not belong to guild {guild_id}.");
                }
                Ok(is_text(channel.kind))
            }
            Err(error) if refused(&error).is_some() => Ok(false),
            Err(error) => Err(error),
        }
    }
}

fn is_text(kind: ChannelType) -> bool {
    !matches!(
        kind,
        ChannelType::GuildCategory
            | ChannelType::GuildForum
            | ChannelType::GuildMedia
            | ChannelType::GuildDirectory
            | ChannelType::Unknown(_)
    )
}
