use serde_json::Value;
use traveller::db;
use traveller::handlers::bans_sharing::share::{
    ACTOR_ID_FIELD, Ban, NO_REASON, REASON_FIELD, Reach, TARGET_ID_FIELD, ban_command_text,
    ban_embed, embed_field, embed_reason, fan_out,
};
use twilight_model::id::Id;

use crate::support::{
    BAN_MEMBERS, HOME, Server, Test, World, all_disabled, embed, text, user_model,
};

const AWAY: u64 = 3000;
const AWAY_CHANNEL: u64 = 3001;

pub fn ban(reason: Option<&str>) -> Ban {
    Ban {
        guild_id: Id::new(HOME),
        guild_name: "Origin".to_owned(),
        actor: user_model(10, "mod"),
        target: user_model(20, "troll"),
        reason: reason.map(str::to_owned),
    }
}

/// A bot on another server too, which has ban sharing set up.
async fn away(world: World, permissions: u64) -> Option<Test> {
    let server = Server {
        permissions,
        ..Server::new(AWAY)
    };
    let test = Test::new(world, &[Server::new(HOME), server]).await?;
    db::set_bans_sharing_channel(&test.ctx.db, Id::new(AWAY), Id::new(AWAY_CHANNEL))
        .await
        .unwrap();
    Some(test)
}

async fn trust(test: &Test) {
    db::add_trusted_moderator(&test.ctx.db, Id::new(AWAY), Id::new(10), "Mod", Id::new(3))
        .await
        .unwrap();
}

fn reach(delivered: usize, total: usize) -> Reach {
    Reach { delivered, total }
}

#[test]
fn the_embed_carries_what_the_buttons_read_back() {
    let embed = ban_embed(&ban(Some("spam")), "Title");
    assert_eq!(embed_field(&embed, TARGET_ID_FIELD), Some("20"));
    assert_eq!(embed_field(&embed, ACTOR_ID_FIELD), Some("10"));
    assert_eq!(embed_field(&embed, "guild_id"), Some("1000"));
    assert_eq!(embed_reason(&embed), Some("spam"));
}

#[test]
fn an_absent_reason_has_a_stand_in() {
    let embed = ban_embed(&ban(None), "Title");
    assert_eq!(embed_field(&embed, REASON_FIELD), Some(NO_REASON));
    assert_eq!(embed_reason(&embed), None);
}

#[test]
fn the_command_leaves_delete_messages_empty() {
    assert_eq!(
        ban_command_text(Id::new(20), Some("spam")),
        "/ban user:20 delete_messages: reason: spam"
    );
    assert_eq!(
        ban_command_text(Id::new(20), None),
        "/ban user:20 delete_messages:"
    );
}

#[tokio::test]
async fn posts_the_notice_and_the_command() {
    let test = require!(away(World::default(), BAN_MEMBERS).await);
    let result = fan_out(&test.ctx, &ban(Some("spam"))).await.unwrap();
    assert_eq!(result, reach(1, 1));
    let posted = test.posted(AWAY_CHANNEL).await;
    assert_eq!(posted.len(), 2);
    assert_eq!(
        text(embed(&posted[0]), "title"),
        "Новий бан на іншому сервері"
    );
    assert!(!all_disabled(&posted[0]));
    assert_eq!(posted[1]["message_reference"]["message_id"], "77");
    assert!(text(&posted[1], "content").starts_with("/ban user:20"));
}

#[tokio::test]
async fn bans_automatically_for_a_trusted_moderator() {
    let test = require!(away(World::default(), BAN_MEMBERS).await);
    trust(&test).await;
    fan_out(&test.ctx, &ban(Some("спам"))).await.unwrap();
    assert_eq!(test.bans(AWAY, 20).await, [Some("спам".to_owned())]);
    // No follow-up command: there is nothing left to do by hand.
    let posted = test.posted(AWAY_CHANNEL).await;
    assert_eq!(posted.len(), 1);
    assert!(text(embed(&posted[0]), "description").contains("застосовано автоматично"));
    assert!(all_disabled(&posted[0]));
}

#[tokio::test]
async fn offers_buttons_when_the_automatic_ban_is_refused() {
    let world = World {
        ban_status: Some(403),
        ..World::default()
    };
    let test = require!(away(world, BAN_MEMBERS).await);
    trust(&test).await;
    fan_out(&test.ctx, &ban(None)).await.unwrap();
    assert!(!all_disabled(&test.posted(AWAY_CHANNEL).await[0]));
}

/// A send failure must not lead to the manual flow, which would offer live
/// buttons for a user who is already banned on that server.
#[tokio::test]
async fn posts_once_when_the_automatic_ban_went_through() {
    let world = World {
        muted: [AWAY_CHANNEL].into(),
        ..World::default()
    };
    let test = require!(away(world, BAN_MEMBERS).await);
    trust(&test).await;
    let result = fan_out(&test.ctx, &ban(None)).await.unwrap();
    assert_eq!(test.bans(AWAY, 20).await.len(), 1);
    assert_eq!(test.posted(AWAY_CHANNEL).await.len(), 1);
    // The ban did land; only what was announced is counted.
    assert_eq!(result, reach(0, 1));
}

#[tokio::test]
async fn omits_buttons_where_the_bot_cannot_ban() {
    let test = require!(away(World::default(), 0).await);
    trust(&test).await;
    fan_out(&test.ctx, &ban(None)).await.unwrap();
    assert!(test.bans(AWAY, 20).await.is_empty());
    let posted = &test.posted(AWAY_CHANNEL).await[0];
    assert_eq!(posted.get("components"), None::<&Value>);
    assert!(text(&embed(posted)["footer"], "text").contains("відсутні права на бан"));
}

#[tokio::test]
async fn keeps_going_when_a_server_fails() {
    let test = require!(away(World::default(), BAN_MEMBERS).await);
    // A server the bot is no longer on.
    db::set_bans_sharing_channel(&test.ctx.db, Id::new(2), Id::new(3))
        .await
        .unwrap();
    let result = fan_out(&test.ctx, &ban(None)).await.unwrap();
    assert_eq!(result, reach(1, 2));
}

#[tokio::test]
async fn counts_a_notice_without_its_command() {
    let world = World {
        replies_fail: true,
        ..World::default()
    };
    let test = require!(away(world, BAN_MEMBERS).await);
    assert_eq!(fan_out(&test.ctx, &ban(None)).await.unwrap(), reach(1, 1));
}
