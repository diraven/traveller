use serde_json::{Value, json};
use traveller::db;
use traveller::handlers::bans_sharing::share::{BAN_BUTTON, SKIP_BUTTON, ban_embed};
use twilight_model::id::Id;

use crate::share::ban;
use crate::support::{
    ADMINISTRATOR, BAN_MEMBERS, HOME, HOME_CHANNEL, Server, Test, VIEW_AUDIT_LOG, World,
    all_disabled, click, embed, subcommand, text, user, user_command,
};

const OUTSIDER: u64 = 123_456_789_012_345_678;

async fn home(world: World) -> Option<Test> {
    Test::new(world, &[Server::new(HOME)]).await
}

async fn configured(world: World) -> Option<Test> {
    let test = home(world).await?;
    db::set_bans_sharing_channel(&test.ctx.db, Id::new(HOME), Id::new(HOME_CHANNEL))
        .await
        .unwrap();
    Some(test)
}

fn bans_sharing(permissions: u64, name: &str, options: Value) -> Value {
    let users = [user(20, "troll")];
    subcommand(permissions, "bans_sharing", name, options, &users)
}

fn share(permissions: u64) -> Value {
    let options = json!([
        { "name": "user", "type": 6, "value": "20" },
        { "name": "reason", "type": 3, "value": "spam" },
    ]);
    bans_sharing(permissions, "share", options)
}

async fn claimed(test: &Test) -> bool {
    db::has_seen_ban(&test.ctx.db, Id::new(20)).await.unwrap()
}

#[tokio::test]
async fn share_needs_ban_members() {
    let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
    test.send(share(0)).await.unwrap();
    let (_, data) = test.answer().await;
    assert_eq!(text(embed(&data), "description"), "Відсутній доступ.");
}

#[tokio::test]
async fn share_asks_for_a_notification_channel_first() {
    let test = require!(home(World::default()).await);
    test.send(share(BAN_MEMBERS)).await.unwrap();
    let (_, data) = test.answer().await;
    assert_eq!(data["flags"], 64);
    assert_eq!(
        text(embed(&data), "title"),
        "Не налаштовано канал сповіщень."
    );
}

#[tokio::test]
async fn share_refuses_a_handled_ban() {
    let test = require!(configured(World::default()).await);
    db::claim_ban(&test.ctx.db, Id::new(20), Id::new(10), None)
        .await
        .unwrap();
    test.send(share(BAN_MEMBERS)).await.unwrap();
    let (kind, data) = test.answer().await;
    assert_eq!(kind, 4);
    assert_eq!(text(embed(&data), "title"), "Бан вже опрацьовано");
}

#[tokio::test]
async fn share_checks_the_user_really_is_banned() {
    let test = require!(configured(World::default()).await);
    test.send(share(BAN_MEMBERS)).await.unwrap();
    assert_eq!(test.answer().await.0, 5);
    assert_eq!(
        text(embed(&test.edit().await), "title"),
        "Користувача не забанено"
    );
    // Nothing recorded, so the ban can still be shared once it is real.
    assert!(!claimed(&test).await);
}

#[tokio::test]
async fn share_records_the_ban_and_posts_a_local_notice() {
    for interaction in [
        share(BAN_MEMBERS),
        user_command(BAN_MEMBERS, "Поширити бан", &user(20, "troll")),
    ] {
        let world = World {
            banned: [20].into(),
            ..World::default()
        };
        let test = require!(configured(world).await);
        test.send(interaction).await.unwrap();
        assert!(claimed(&test).await);
        let posted = test.posted(HOME_CHANNEL).await;
        assert_eq!(posted.len(), 1);
        assert_eq!(
            text(embed(&posted[0]), "title"),
            "Новий бан на цьому сервері"
        );
        assert_eq!(text(embed(&test.edit().await), "title"), "Бан поширено");
    }
}

#[tokio::test]
async fn tells_the_user_about_a_failure() {
    let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
    test.ctx.db.close().await;
    test.send(share(BAN_MEMBERS)).await.unwrap();
    let (_, data) = test.answer().await;
    assert_eq!(data["flags"], 64);
    assert_eq!(
        text(embed(&data), "description"),
        "Спробуйте ще раз пізніше."
    );
}

fn moderator(name: &str, id: &str) -> Value {
    let options = json!([{ "name": "user_id", "type": 3, "value": id }]);
    bans_sharing(BAN_MEMBERS, name, options)
}

#[tokio::test]
async fn trusts_a_moderator_from_another_server_once() {
    let world = World {
        users: vec![user(OUTSIDER, "outsider")],
        ..World::default()
    };
    let test = require!(home(world).await);
    let add = || moderator("add_trusted_moderator", "123456789012345678");
    test.send(add()).await.unwrap();
    let trusted = db::list_trusted_moderators(&test.ctx.db, Id::new(HOME));
    let trusted = trusted.await.unwrap();
    assert_eq!(trusted[0].user_id.get(), OUTSIDER);
    assert_eq!(trusted[0].user_global_name, format!("User {OUTSIDER}"));

    test.send(add()).await.unwrap();
    let answers = test.answers().await;
    assert_eq!(text(embed(&answers[0].1), "title"), "Успішно");
    assert!(text(embed(&answers[1].1), "description").contains("вже є довіреним"));

    test.send(moderator("remove_trusted_moderator", "123456789012345678"))
        .await
        .unwrap();
    let removed = &test.answers().await[2].1;
    assert!(text(embed(removed), "description").contains(&format!("User {OUTSIDER}")));
}

/// Text that is no snowflake, or one too long for a signed bigint column, must
/// not reach the database: offline, a query would fail.
#[tokio::test]
async fn reports_unknown_and_malformed_ids() {
    for id in [
        "999999999999999999",
        "not-a-snowflake",
        "99999999999999999999",
    ] {
        let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
        test.send(moderator("add_trusted_moderator", id))
            .await
            .unwrap();
        let (_, data) = test.answer().await;
        assert_eq!(text(embed(&data), "title"), "Користувача не знайдено");
    }
    for id in ["not-a-snowflake", "99999999999999999999"] {
        let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
        test.send(moderator("remove_trusted_moderator", id))
            .await
            .unwrap();
        let (_, data) = test.answer().await;
        assert_eq!(text(embed(&data), "title"), "Користувача не знайдено");
    }
}

/// Only a test message reveals a channel the bot can see but not post in.
#[tokio::test]
async fn set_channel_stores_only_a_channel_it_can_post_in() {
    let options = json!([{ "name": "channel", "type": 7, "value": HOME_CHANNEL.to_string() }]);
    for (muted, title, stored) in [
        (vec![], "Змінено канал сповіщень бота", true),
        (vec![HOME_CHANNEL], "Відсутній доступ", false),
    ] {
        let world = World {
            muted: muted.into_iter().collect(),
            ..World::default()
        };
        let test = require!(home(world).await);
        test.send(bans_sharing(ADMINISTRATOR, "set_channel", options.clone()))
            .await
            .unwrap();
        assert_eq!(test.posted(HOME_CHANNEL).await.len(), 1);
        assert_eq!(text(embed(&test.edit().await), "title"), title);
        let settings = db::get_guild(&test.ctx.db, Id::new(HOME)).await.unwrap();
        assert_eq!(settings.bans_sharing_channel_id.is_some(), stored);
    }
}

#[tokio::test]
async fn check_config_reports_problems() {
    let world = World {
        muted: [HOME_CHANNEL].into(),
        ..World::default()
    };
    let test = require!(configured(world).await);
    test.send(bans_sharing(ADMINISTRATOR, "check_config", json!([])))
        .await
        .unwrap();
    let edit = test.edit().await;
    let fields = &embed(&edit)["fields"];
    assert_eq!(
        text(&fields[0], "name"),
        "Відсутній дозвіл на перегляд Audit Log."
    );
    assert_eq!(text(&fields[1], "value"), "Discord відповів помилкою 403.");
}

#[tokio::test]
async fn check_config_says_all_is_well() {
    let server = Server {
        permissions: VIEW_AUDIT_LOG,
        ..Server::new(HOME)
    };
    let test = require!(Test::new(World::default(), &[server]).await);
    db::set_bans_sharing_channel(&test.ctx.db, Id::new(HOME), Id::new(HOME_CHANNEL))
        .await
        .unwrap();
    test.send(bans_sharing(ADMINISTRATOR, "check_config", json!([])))
        .await
        .unwrap();
    assert_eq!(test.posted(HOME_CHANNEL).await.len(), 2);
    assert_eq!(
        text(embed(&test.edit().await), "description"),
        "Все ок.\nДовірені модератори: немає"
    );
}

/// The notice's embed, naming another server than the one it is clicked in.
fn notice(reason: Option<&str>) -> Value {
    let mut ban = ban(reason);
    ban.guild_id = Id::new(5);
    json!([ban_embed(&ban, "Title")])
}

#[tokio::test]
async fn bans_in_the_server_the_button_was_clicked_in() {
    for reason in [Some("spam"), None] {
        let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
        test.send(click(BAN_MEMBERS, BAN_BUTTON, false, notice(reason)))
            .await
            .unwrap();
        assert_eq!(test.answer().await.0, 6);
        assert_eq!(test.bans(HOME, 20).await, [reason.map(str::to_owned)]);
        let edit = test.edit().await;
        assert!(text(embed(&edit), "description").contains("теж забанено"));
        assert!(all_disabled(&edit));
    }
}

/// A failed attempt writes a status but leaves the buttons live on purpose.
#[tokio::test]
async fn allows_a_retry_after_a_failed_ban() {
    let world = World {
        ban_status: Some(403),
        ..World::default()
    };
    let test = Test::offline(world, &[Server::new(HOME)]).await;
    test.send(click(BAN_MEMBERS, BAN_BUTTON, false, notice(None)))
        .await
        .unwrap();
    let edit = test.edit().await;
    assert!(text(embed(&edit), "description").contains("Discord відповів 403"));
    assert!(!all_disabled(&edit));

    test.world.lock().unwrap().ban_status = None;
    test.send(click(
        BAN_MEMBERS,
        BAN_BUTTON,
        false,
        edit["embeds"].clone(),
    ))
    .await
    .unwrap();
    assert!(text(embed(&test.edit().await), "description").contains("теж забанено"));
}

#[tokio::test]
async fn refuses_a_click_without_ban_members() {
    for button in [BAN_BUTTON, SKIP_BUTTON] {
        let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
        test.send(click(0, button, false, notice(None)))
            .await
            .unwrap();
        assert!(test.bans(HOME, 20).await.is_empty());
        let (kind, data) = test.answer().await;
        assert_eq!(kind, 4);
        assert_eq!(text(embed(&data), "description"), "Відсутній доступ.");
    }
}

/// A stale client must not relabel a banned user as ignored.
#[tokio::test]
async fn refuses_a_settled_notice() {
    for button in [BAN_BUTTON, SKIP_BUTTON] {
        let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
        test.send(click(BAN_MEMBERS, button, true, notice(None)))
            .await
            .unwrap();
        assert!(test.bans(HOME, 20).await.is_empty());
        let (kind, data) = test.answer().await;
        assert_eq!(kind, 4);
        assert_eq!(
            text(embed(&data), "description"),
            "Це сповіщення вже опрацьовано."
        );
    }
}

#[tokio::test]
async fn marks_a_notice_ignored() {
    let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
    test.send(click(BAN_MEMBERS, SKIP_BUTTON, false, notice(None)))
        .await
        .unwrap();
    let (kind, data) = test.answer().await;
    assert_eq!(kind, 7);
    assert!(text(embed(&data), "description").contains("проігноровано"));
    assert!(all_disabled(&data));
}
