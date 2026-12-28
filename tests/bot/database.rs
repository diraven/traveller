use sqlx::PgPool;
use traveller::db;
use traveller::migrate::migrate;
use twilight_model::id::Id;

use crate::support::database;

async fn reason(db: &PgPool, user: i64) -> Option<String> {
    sqlx::query_scalar("SELECT reason FROM bans_sharing_bans WHERE id_ = $1")
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn applies_migrations_once() {
    let db = require!(database().await);
    assert!(migrate(&db).await.unwrap().is_empty());
}

#[tokio::test]
async fn keeps_large_snowflakes_whole() {
    let db = require!(database().await);
    let big = 1_234_567_890_123_456_789;
    db::set_bans_sharing_channel(&db, Id::new(big), Id::new(big))
        .await
        .unwrap();
    assert_eq!(db::list_guild_ids(&db).await.unwrap(), [Id::new(big)]);
    let guild = db::get_guild(&db, Id::new(big)).await.unwrap();
    assert_eq!(guild.bans_sharing_channel_id, Some(Id::new(big)));
}

#[tokio::test]
async fn keeps_each_setting_when_others_change() {
    let db = require!(database().await);
    let guild = Id::new(1);
    db::set_bans_sharing_channel(&db, guild, Id::new(3000))
        .await
        .unwrap();
    db::set_verification_role(&db, guild, Id::new(4000))
        .await
        .unwrap();
    db::upsert_guild(&db, guild, "Renamed").await.unwrap();
    let stored = db::get_guild(&db, guild).await.unwrap();
    assert_eq!(stored.bans_sharing_channel_id, Some(Id::new(3000)));
    assert_eq!(stored.verification_role_id, Some(Id::new(4000)));
}

#[tokio::test]
async fn lists_sharing_channels_except_the_origin_server() {
    let db = require!(database().await);
    for guild in [1, 2] {
        db::set_bans_sharing_channel(&db, Id::new(guild), Id::new(3000 + guild))
            .await
            .unwrap();
    }
    db::set_verification_role(&db, Id::new(3), Id::new(4000))
        .await
        .unwrap();
    let channels = db::list_bans_sharing_channels(&db, Id::new(1))
        .await
        .unwrap();
    assert_eq!(
        channels,
        [db::BansSharingChannel {
            guild_id: Id::new(2),
            channel_id: Id::new(3002),
        }]
    );
}

#[tokio::test]
async fn trusts_moderators_per_server() {
    let db = require!(database().await);
    let (guild, moderator, by) = (Id::new(1), Id::new(2), Id::new(3));
    let add = |guild, user, name| db::add_trusted_moderator(&db, guild, user, name, by);
    assert!(add(guild, moderator, "Mod").await.unwrap());
    // A duplicate is reported rather than failing.
    assert!(!add(guild, moderator, "Mod").await.unwrap());
    assert!(add(Id::new(9), Id::new(8), "Other").await.unwrap());

    assert!(
        db::is_trusted_moderator(&db, guild, moderator)
            .await
            .unwrap()
    );
    assert!(
        !db::is_trusted_moderator(&db, Id::new(9), moderator)
            .await
            .unwrap()
    );
    let listed = db::list_trusted_moderators(&db, guild).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].user_id, moderator);

    let remove = || db::remove_trusted_moderator(&db, guild, moderator);
    assert_eq!(remove().await.unwrap().as_deref(), Some("Mod"));
    assert_eq!(remove().await.unwrap(), None);
}

#[tokio::test]
async fn grants_a_claim_to_exactly_one_caller() {
    let db = require!(database().await);
    let user = Id::new(20);
    assert!(!db::has_seen_ban(&db, user).await.unwrap());
    assert!(
        db::claim_ban(&db, user, Id::new(10), Some("spam"))
            .await
            .unwrap()
    );
    // The second server to ban the same user must be told it lost the race, not
    // fail on the primary key.
    assert!(!db::claim_ban(&db, user, Id::new(11), None).await.unwrap());
    assert!(db::has_seen_ban(&db, user).await.unwrap());
    assert_eq!(reason(&db, 20).await.as_deref(), Some("spam"));

    db::release_ban(&db, user).await.unwrap();
    assert!(!db::has_seen_ban(&db, user).await.unwrap());
    assert!(db::claim_ban(&db, user, Id::new(11), None).await.unwrap());
    assert_eq!(reason(&db, 20).await, None);
}

#[tokio::test]
async fn truncates_a_reason_wider_than_the_column() {
    let db = require!(database().await);
    // Discord allows 512 characters in an audit log reason; the column holds 500.
    db::claim_ban(&db, Id::new(22), Id::new(10), Some(&"ї".repeat(512)))
        .await
        .unwrap();
    assert_eq!(reason(&db, 22).await.unwrap().chars().count(), 500);
}

#[tokio::test]
async fn removes_trusted_moderators_along_with_the_server() {
    let db = require!(database().await);
    let guild = Id::new(1);
    db::upsert_guild(&db, guild, "Server").await.unwrap();
    db::add_trusted_moderator(&db, guild, Id::new(2), "Mod", Id::new(3))
        .await
        .unwrap();
    db::delete_guild(&db, guild).await.unwrap();
    assert!(db::list_guild_ids(&db).await.unwrap().is_empty());
    assert!(
        db::list_trusted_moderators(&db, guild)
            .await
            .unwrap()
            .is_empty()
    );
}
