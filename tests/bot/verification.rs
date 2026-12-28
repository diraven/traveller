use serde_json::{Value, json};
use traveller::db;
use twilight_model::id::Id;

use crate::support::{
    ADMINISTRATOR, HOME, MANAGE_ROLES, ME, Server, Test, World, command, embed, subcommand, text,
    user,
};

const ROLE: u64 = 2000;

/// A bot whose home server has the verification role set.
async fn configured(world: World, server: Server) -> Option<Test> {
    let test = Test::new(world, &[server]).await?;
    db::set_verification_role(&test.ctx.db, Id::new(HOME), Id::new(ROLE))
        .await
        .unwrap();
    Some(test)
}

/// `/verify` by user 1, holding `mine`, on user `target`, holding `theirs`.
fn verify(target: u64, mine: &[u64], theirs: Option<&[u64]>) -> Value {
    let ids = |roles: &[u64]| roles.iter().map(u64::to_string).collect::<Vec<_>>();
    let options = json!([{ "name": "member", "type": 6, "value": target.to_string() }]);
    let mut command = command(0, "verify", options, &[user(target, "iva")]);
    command["member"]["roles"] = json!(ids(mine));
    if let Some(theirs) = theirs {
        command["data"]["resolved"]["members"] = json!({ target.to_string(): {
            "roles": ids(theirs), "permissions": "0", "flags": 0, "pending": false,
            "joined_at": "2026-01-01T00:00:00.000000+00:00",
        }});
    }
    command
}

async fn reply(test: &Test, interaction: Value) -> String {
    test.send(interaction).await.unwrap();
    let (kind, data) = test.answer().await;
    assert_eq!(kind, 4);
    text(embed(&data), "description").to_owned()
}

#[tokio::test]
async fn refuses_self_verification_and_the_bot() {
    for (target, answer) in [(1, "Самоверифікацією"), (ME, "А мене за шо?)")]
    {
        let test = Test::offline(World::default(), &[Server::new(HOME)]).await;
        assert!(
            reply(&test, verify(target, &[], None))
                .await
                .starts_with(answer)
        );
    }
}

#[tokio::test]
async fn points_at_check_config_without_a_role() {
    let test = require!(Test::new(World::default(), &[Server::new(HOME)]).await);
    let answer = reply(&test, verify(2, &[], Some(&[]))).await;
    assert!(answer.contains("/verification check_config"));
}

#[tokio::test]
async fn explains_why_a_member_cannot_be_verified() {
    for (mine, theirs, answer) in [
        (&[][..], Some(&[][..]), "Тільки верифіковані"),
        (&[ROLE], None, "не знайдено на цьому сервері"),
        (&[ROLE], Some(&[ROLE]), "вже верифіковано"),
    ] {
        let test = require!(configured(World::default(), Server::new(HOME)).await);
        assert!(reply(&test, verify(2, mine, theirs)).await.contains(answer));
    }
}

#[tokio::test]
async fn grants_the_role_naming_the_moderator() {
    let test = require!(configured(World::default(), Server::new(HOME)).await);
    test.send(verify(2, &[ROLE], Some(&[]))).await.unwrap();
    assert_eq!(test.answer().await.0, 5);
    let granted = test
        .reasons(&format!("/guilds/{HOME}/members/2/roles/{ROLE}"))
        .await;
    assert_eq!(granted, [Some("<@1> 'mod' (1)".to_owned())]);
    assert_eq!(embed(&test.edit().await)["color"], 0x2e_cc71);
}

#[tokio::test]
async fn points_at_check_config_when_discord_refuses() {
    let world = World {
        role_status: Some(403),
        ..World::default()
    };
    let test = require!(configured(world, Server::new(HOME)).await);
    test.send(verify(2, &[ROLE], Some(&[]))).await.unwrap();
    let edit = test.edit().await;
    assert!(text(embed(&edit), "description").contains("/verification check_config"));
}

#[tokio::test]
async fn set_role_is_for_administrators() {
    let options = json!([{ "name": "role", "type": 8, "value": ROLE.to_string() }]);
    let set_role = |permissions| {
        subcommand(
            permissions,
            "verification",
            "set_role",
            options.clone(),
            &[],
        )
    };
    let test = require!(Test::new(World::default(), &[Server::new(HOME)]).await);
    let stored = || db::get_guild(&test.ctx.db, Id::new(HOME));
    test.send(set_role(0)).await.unwrap();
    assert_eq!(stored().await.unwrap().verification_role_id, None);
    let (_, refusal) = test.answer().await;
    assert_eq!(text(embed(&refusal), "description"), "Відсутній доступ.");

    test.send(set_role(ADMINISTRATOR)).await.unwrap();
    assert_eq!(
        stored().await.unwrap().verification_role_id,
        Some(Id::new(ROLE))
    );
}

async fn check_config(server: Server) -> Option<Value> {
    let test = configured(World::default(), server).await?;
    test.send(subcommand(
        ADMINISTRATOR,
        "verification",
        "check_config",
        json!([]),
        &[],
    ))
    .await
    .unwrap();
    Some(embed(&test.edit().await).clone())
}

#[tokio::test]
async fn check_config_reports_problems() {
    let report = require!(check_config(Server::new(HOME)).await);
    assert_eq!(report["color"], 0xe7_4c3c);
    let problems: Vec<&str> = (0..2)
        .map(|index| text(&report["fields"][index], "name"))
        .collect();
    assert_eq!(
        problems,
        [
            "Відсутній дозвіл на управління ролями.",
            "Роль верифікації не знайдено."
        ]
    );

    let above = Server {
        permissions: MANAGE_ROLES,
        role: Some((ROLE, 11)),
        ..Server::new(HOME)
    };
    let report = require!(check_config(above).await);
    assert!(text(&report["fields"][0], "name").starts_with("Відсутній дозвіл для видачі ролі"));
}

#[tokio::test]
async fn check_config_says_all_is_well() {
    let below = Server {
        permissions: MANAGE_ROLES,
        role: Some((ROLE, 3)),
        ..Server::new(HOME)
    };
    let report = require!(check_config(below).await);
    assert_eq!(text(&report, "description"), "Все ок.");
}
