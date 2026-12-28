use sqlx::PgPool;
use traveller::db;
use traveller::guilds::{Guilds, Membership};
use twilight_model::gateway::event::Event;
use twilight_model::gateway::payload::incoming::{GuildDelete, GuildUpdate};
use twilight_model::guild::Permissions;
use twilight_model::id::Id;

use crate::support::{BAN_MEMBERS, ME, Server, database};

async fn names(db: &PgPool) -> Vec<(i64, Option<String>)> {
    sqlx::query_as("SELECT id_, name FROM guilds ORDER BY id_")
        .fetch_all(db)
        .await
        .unwrap()
}

fn deleted(id: u64, unavailable: Option<bool>) -> Event {
    Event::GuildDelete(GuildDelete {
        id: Id::new(id),
        unavailable,
    })
}

#[tokio::test]
async fn stores_the_servers_the_bot_is_in_and_wipes_the_rest() {
    let db = require!(database().await);
    // A server that removed the bot while it was offline.
    db::upsert_guild(&db, Id::new(70), "Gone").await.unwrap();
    let guilds = Guilds::new(Id::new(ME));
    guilds.update(&Server::new(1000).event());
    guilds.reconcile(&db).await.unwrap();
    assert_eq!(names(&db).await, [(1000, Some("Test Guild".to_owned()))]);
}

#[tokio::test]
async fn keeps_a_server_joined_while_reconciling() {
    let db = require!(database().await);
    let guilds = Guilds::new(Id::new(ME));
    guilds.update(&Server::new(1000).event());
    // Holds up the first write until the bot has joined another server.
    let mut joining = db.begin().await.unwrap();
    sqlx::query("LOCK TABLE guilds IN EXCLUSIVE MODE")
        .execute(&mut *joining)
        .await
        .unwrap();
    let join = async {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        guilds.update(&Server::new(2000).event());
        sqlx::query("INSERT INTO guilds (id_, name) VALUES (2000, 'New')")
            .execute(&mut *joining)
            .await
            .unwrap();
        joining.commit().await.unwrap();
    };
    let (reconciled, ()) = tokio::join!(guilds.reconcile(&db), join);
    reconciled.unwrap();
    let ids: Vec<i64> = names(&db).await.into_iter().map(|(id, _)| id).collect();
    assert_eq!(ids, [1000, 2000]);
}

/// Writing a server in the middle of an outage would blank a name the database
/// already has; wiping it would break PRIVACY.md's promise the other way.
#[tokio::test]
async fn leaves_a_server_in_an_outage_alone() {
    let db = require!(database().await);
    db::upsert_guild(&db, Id::new(1000), "Known").await.unwrap();
    let guilds = Guilds::new(Id::new(ME));
    guilds.expect(Id::new(1000));
    guilds.reconcile(&db).await.unwrap();
    assert_eq!(names(&db).await, [(1000, Some("Known".to_owned()))]);
}

#[test]
fn tells_joining_and_leaving_from_an_outage() {
    let guilds = Guilds::new(Id::new(ME));
    let server = Server::new(1000).event();
    assert_eq!(
        guilds.update(&server),
        Some(Membership::Joined(Id::new(1000), "Test Guild".to_owned()))
    );
    assert_eq!(guilds.update(&deleted(1000, Some(true))), None);
    assert_eq!(guilds.update(&server), None);
    assert_eq!(
        guilds.update(&deleted(1000, None)),
        Some(Membership::Left(Id::new(1000)))
    );
    assert!(guilds.get(Id::new(1000)).is_none());
}

#[test]
fn adds_up_the_bots_permissions() {
    let me = Id::new(ME);
    let id = Id::new(1000);
    let allows = |permissions| {
        let guilds = Guilds::new(me);
        let server = Server {
            permissions,
            ..Server::new(1000)
        };
        guilds.update(&server.event());
        let guild = guilds.get(id).unwrap();
        guild.allows(me, id, Permissions::BAN_MEMBERS)
    };
    assert!(allows(BAN_MEMBERS));
    assert!(allows(Permissions::ADMINISTRATOR.bits()));
    assert!(!allows(Permissions::KICK_MEMBERS.bits()));
}

#[test]
fn ranks_equal_positions_by_age() {
    let can_grant = |role, position| {
        let guilds = Guilds::new(Id::new(ME));
        let server = Server {
            role: Some((role, position)),
            ..Server::new(1000)
        };
        guilds.update(&server.event());
        guilds.get(Id::new(1000)).unwrap().can_grant(Id::new(role))
    };
    assert!(can_grant(1003, 9));
    assert!(!can_grant(1003, 11));
    // The bot's own role is 1002, so of two at its position the newer is below.
    assert!(can_grant(1003, 10));
    assert!(!can_grant(1001, 10));
}

#[test]
fn follows_a_rename() {
    let guilds = Guilds::new(Id::new(ME));
    let event = Server::new(1000).event();
    guilds.update(&event);
    let Event::GuildCreate(created) = event else {
        unreachable!()
    };
    let mut guild = serde_json::to_value(&*created).unwrap();
    guild["name"] = "Renamed".into();
    let updated: GuildUpdate = serde_json::from_value(guild).unwrap();
    assert_eq!(guilds.update(&Event::GuildUpdate(Box::new(updated))), None);
    assert_eq!(
        guilds.get(Id::new(1000)).unwrap().name.as_deref(),
        Some("Renamed")
    );
}
