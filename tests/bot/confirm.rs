use serde_json::{Value, json};
use traveller::db;
use traveller::discord::with_description;
use traveller::handlers::bans_sharing::confirm::{
    NO_SHARE_BUTTON, SHARE_BUTTON, expire_prompt, on_audit_log_entry, prompt_to_share,
};
use traveller::handlers::bans_sharing::share::ban_embed;
use twilight_model::id::Id;

use crate::share::ban;
use crate::support::{
    BAN_MEMBERS, HOME, HOME_CHANNEL, ME, Server, Test, World, all_disabled, click, embed, message,
    text, user,
};

/// A bot whose home server has a notification channel.
async fn configured(world: World) -> Option<Test> {
    let test = Test::new(world, &[Server::new(HOME)]).await?;
    db::set_bans_sharing_channel(&test.ctx.db, Id::new(HOME), Id::new(HOME_CHANNEL))
        .await
        .unwrap();
    Some(test)
}

fn known_users() -> World {
    World {
        users: vec![user(10, "mod"), user(20, "troll")],
        ..World::default()
    }
}

async fn claimed(test: &Test) -> bool {
    db::has_seen_ban(&test.ctx.db, Id::new(20)).await.unwrap()
}

async fn claim(test: &Test) {
    let claimed = db::claim_ban(&test.ctx.db, Id::new(20), Id::new(10), None).await;
    assert!(claimed.unwrap());
}

#[tokio::test]
async fn asks_the_origin_server_and_claims_the_ban() {
    let test = require!(configured(World::default()).await);
    prompt_to_share(&test.ctx, &ban(Some("spam")))
        .await
        .unwrap();
    assert!(claimed(&test).await);
    let posted = test.posted(HOME_CHANNEL).await;
    assert_eq!(
        text(embed(&posted[0]), "title"),
        "Новий бан на цьому сервері"
    );
    assert!(posted[0]["components"].to_string().contains(SHARE_BUTTON));
    // The copy-pasteable command comes as a reply to the prompt.
    assert!(text(&posted[1], "content").contains("/ban user:20"));
}

#[tokio::test]
async fn skips_a_ban_another_server_claimed() {
    let test = require!(configured(World::default()).await);
    claim(&test).await;
    prompt_to_share(&test.ctx, &ban(None)).await.unwrap();
    assert!(test.posted(HOME_CHANNEL).await.is_empty());
}

/// Another server banning the same user must still get its own prompt.
#[tokio::test]
async fn claims_nothing_without_a_notification_channel() {
    let test = require!(Test::new(World::default(), &[Server::new(HOME)]).await);
    prompt_to_share(&test.ctx, &ban(None)).await.unwrap();
    assert!(!claimed(&test).await);
}

/// Recording the ban while nobody was told would swallow it for the entire
/// network, forever.
#[tokio::test]
async fn releases_the_claim_when_the_prompt_cannot_be_posted() {
    let world = World {
        muted: [HOME_CHANNEL].into(),
        ..World::default()
    };
    let test = require!(configured(world).await);
    prompt_to_share(&test.ctx, &ban(None)).await.unwrap_err();
    assert_eq!(test.posted(HOME_CHANNEL).await.len(), 1);
    assert!(!claimed(&test).await);
}

#[tokio::test]
async fn keeps_the_claim_when_only_the_command_fails() {
    let world = World {
        replies_fail: true,
        ..World::default()
    };
    let test = require!(configured(world).await);
    prompt_to_share(&test.ctx, &ban(None)).await.unwrap();
    assert!(claimed(&test).await);
}

/// The prompt is up, so releasing the ban would let it be shared twice.
#[tokio::test]
async fn keeps_the_claim_when_discords_answer_is_unreadable() {
    let world = World {
        garbled: true,
        ..World::default()
    };
    let test = require!(configured(world).await);
    prompt_to_share(&test.ctx, &ban(None)).await.unwrap();
    assert!(claimed(&test).await);
    assert_eq!(test.posted(HOME_CHANNEL).await.len(), 1);
}

#[tokio::test]
async fn fails_loudly_when_the_channel_is_gone() {
    let test = require!(configured(World::default()).await);
    db::set_bans_sharing_channel(&test.ctx.db, Id::new(HOME), Id::new(4))
        .await
        .unwrap();
    prompt_to_share(&test.ctx, &ban(None)).await.unwrap_err();
    assert!(!claimed(&test).await);
}

fn entry(action: u64, actor: u64) -> twilight_model::guild::audit_log::AuditLogEntry {
    serde_json::from_value(json!({
        "id": "1", "action_type": action, "guild_id": HOME.to_string(), "reason": "spam",
        "user_id": actor.to_string(), "target_id": "20",
    }))
    .unwrap()
}

#[tokio::test]
async fn prompts_for_a_moderators_ban_only() {
    let test = require!(configured(known_users()).await);
    // A kick, and the bot's own ban, which is the echo of a share.
    for ignored in [entry(20, 10), entry(22, ME)] {
        on_audit_log_entry(&test.ctx, ignored).await.unwrap();
        assert!(test.posted(HOME_CHANNEL).await.is_empty());
    }
    on_audit_log_entry(&test.ctx, entry(22, 10)).await.unwrap();
    assert_eq!(test.posted(HOME_CHANNEL).await.len(), 2);
}

/// The prompt's embed, answered if `status` is not empty.
fn prompt(status: &str) -> Value {
    let embed = ban_embed(&ban(Some("spam")), "Title");
    json!([if status.is_empty() {
        embed
    } else {
        with_description(&embed, status)
    }])
}

#[tokio::test]
async fn refuses_a_click_without_ban_members() {
    for button in [SHARE_BUTTON, NO_SHARE_BUTTON] {
        let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
        test.send(click(0, button, false, prompt("")))
            .await
            .unwrap();
        let (kind, data) = test.answer().await;
        assert_eq!(kind, 4);
        assert_eq!(text(embed(&data), "description"), "Відсутній доступ.");
    }
}

/// Discord leaves stale buttons clickable.
#[tokio::test]
async fn refuses_an_answered_prompt() {
    for button in [SHARE_BUTTON, NO_SHARE_BUTTON] {
        let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
        let answered = prompt("**Статус:** проігноровано");
        test.send(click(BAN_MEMBERS, button, false, answered))
            .await
            .unwrap();
        let (kind, data) = test.answer().await;
        assert_eq!(kind, 4);
        assert_eq!(
            text(embed(&data), "description"),
            "Цей бан вже опрацьовано."
        );
    }
}

#[tokio::test]
async fn shares_and_reports_the_reach() {
    let test = require!(configured(known_users()).await);
    test.send(click(BAN_MEMBERS, SHARE_BUTTON, false, prompt("")))
        .await
        .unwrap();
    let (kind, data) = test.answer().await;
    assert_eq!(kind, 7);
    assert!(text(embed(&data), "description").contains("поширюється"));
    assert!(all_disabled(&data));
    let edit = test.edit().await;
    assert!(text(embed(&edit), "description").contains("поширено на 0 з 0 серверів"));
}

/// The lookup may have been a transient failure, and nobody was notified.
#[tokio::test]
async fn releases_the_claim_when_the_users_cannot_be_found() {
    let test = require!(configured(World::default()).await);
    claim(&test).await;
    test.send(click(BAN_MEMBERS, SHARE_BUTTON, false, prompt("")))
        .await
        .unwrap();
    // Acknowledged first, so the click cannot time out.
    assert_eq!(test.answer().await.0, 7);
    let edit = test.edit().await;
    assert!(text(embed(&edit), "description").contains("дані бану неповні"));
    assert!(!claimed(&test).await);
}

#[tokio::test]
async fn releases_the_claim_when_the_fan_out_cannot_start() {
    let test = require!(configured(known_users()).await);
    claim(&test).await;
    sqlx::raw_sql("DROP TABLE guilds")
        .execute(&test.ctx.db)
        .await
        .unwrap();
    test.send(click(BAN_MEMBERS, SHARE_BUTTON, false, prompt("")))
        .await
        .unwrap();
    let edit = test.edit().await;
    assert!(text(embed(&edit), "description").contains("не вдалося поширити."));
    assert!(!claimed(&test).await);
    // The moderator is also told privately.
    let told = test
        .requests("POST", |path| path.starts_with("/webhooks/"))
        .await;
    assert_eq!(told[0]["flags"], 64);
}

#[tokio::test]
async fn declines_a_prompt() {
    let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
    test.send(click(BAN_MEMBERS, NO_SHARE_BUTTON, false, prompt("")))
        .await
        .unwrap();
    let (kind, data) = test.answer().await;
    assert_eq!(kind, 7);
    assert!(text(embed(&data), "description").contains("проігноровано"));
    assert!(all_disabled(&data));
}

#[tokio::test]
async fn expires_only_an_unanswered_prompt() {
    for (status, edits) in [("", 1), ("**Статус:** поширено", 0)] {
        let world = World {
            message: Some(message(77, HOME_CHANNEL, prompt(status))),
            ..World::default()
        };
        let test = Test::offline(world, &[Server::new(HOME)]).await;
        expire_prompt(&test.ctx, Id::new(HOME_CHANNEL), Id::new(77))
            .await
            .unwrap();
        let edited = test
            .requests("PATCH", |path| path.ends_with("/messages/77"))
            .await;
        assert_eq!(edited.len(), edits);
        assert!(edited.iter().all(all_disabled));
    }
}
