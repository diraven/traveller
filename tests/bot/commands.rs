use serde_json::json;
use traveller::commands;
use traveller::faq_entries::FAQ_ENTRIES;
use traveller::handlers::rusni_pyzda::fetch_losses;
use traveller::handlers::slap::{SLAP_TEMPLATES, render};
use twilight_model::id::Id;
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::support::{HOME, Server, Test, World, click, command, embed, subcommand, text, user};

async fn home() -> Test {
    Test::offline(World::default(), &[Server::new(HOME)]).await
}

#[tokio::test]
async fn faq_replies_with_the_entry() {
    let test = home().await;
    let entry = &FAQ_ENTRIES[0];
    test.send(subcommand(0, "faq", entry.name, json!([]), &[]))
        .await
        .unwrap();
    let (kind, data) = test.answer().await;
    assert_eq!(kind, 4);
    assert_eq!(text(embed(&data), "title"), entry.title);
    assert_eq!(text(embed(&data), "description"), entry.description);
}

#[tokio::test]
async fn faq_answers_unknown_sections_privately() {
    let test = home().await;
    test.send(subcommand(0, "faq", "nope", json!([]), &[]))
        .await
        .unwrap();
    assert_eq!(test.answer().await.1["flags"], 64);
}

#[test]
fn registers_every_faq_entry() {
    let faq = &commands::all()[0];
    let names: Vec<&str> = faq.options.iter().map(|o| o.name.as_str()).collect();
    let entries: Vec<&str> = FAQ_ENTRIES.iter().map(|entry| entry.name).collect();
    assert_eq!(names, entries);
}

#[test]
fn slap_leaves_no_placeholders() {
    for template in SLAP_TEMPLATES {
        let rendered = render(template, Id::new(1), Id::new(2));
        assert!(rendered.contains("<@1>") && rendered.contains("<@2>"));
        assert!(!rendered.contains(['{', '}']), "{rendered}");
    }
}

#[tokio::test]
async fn slap_mentions_both() {
    let test = home().await;
    let options = json!([{ "name": "member", "type": 6, "value": "2" }]);
    test.send(command(0, "slap", options, &[user(2, "iva")]))
        .await
        .unwrap();
    let (_, data) = test.answer().await;
    assert_eq!(text(embed(&data), "title"), "Йой!");
    let description = text(embed(&data), "description");
    assert!(description.contains("<@1>") && description.contains("<@2>"));
}

#[tokio::test]
async fn explains_buttons_of_the_first_bot() {
    let test = home().await;
    test.send(click(0, "c0ffee", false, json!([])))
        .await
        .unwrap();
    let (_, data) = test.answer().await;
    assert_eq!(data["flags"], 64);
    assert_eq!(text(embed(&data), "title"), "Кнопка більше не працює");
}

#[tokio::test]
async fn ignores_servers_it_does_not_know() {
    let test = Test::offline(World::default(), &[]).await;
    test.send(subcommand(0, "faq", "svc", json!([]), &[]))
        .await
        .unwrap();
    assert!(test.answers().await.is_empty());
}

async fn losses(answer: serde_json::Value) -> twilight_model::channel::message::Embed {
    let site = MockServer::start().await;
    Mock::given(path("/statistics/latest"))
        .respond_with(ResponseTemplate::new(200).set_body_json(answer))
        .mount(&site)
        .await;
    fetch_losses(&reqwest::Client::new(), &site.uri())
        .await
        .unwrap()
}

#[tokio::test]
async fn losses_keep_their_order_and_show_the_increase() {
    // reqwest needs a TLS provider even for plain HTTP.
    let _test = home().await;
    let embed = losses(json!({ "message": "ok", "data": {
        "date": "2026-09-07", "day": 1657, "resource": "https://russianwarship.rip/",
        "stats": { "tanks": 100, "aircraft": 5 }, "increase": { "tanks": 3 },
    }}))
    .await;
    assert_eq!(embed.title.as_deref(), Some("Втрати ворога"));
    let fields: Vec<_> = embed
        .fields
        .iter()
        .map(|f| (f.name.as_str(), f.value.as_str(), f.inline))
        .collect();
    // Missing from `increase`, so it falls back to zero.
    assert_eq!(
        fields,
        [("tanks", "100 (+3)", true), ("aircraft", "5 (+0)", true)]
    );
    assert!(embed.footer.unwrap().text.contains("1657й день війни"));
}

#[tokio::test]
async fn losses_report_upstream_errors() {
    let _test = home().await;
    let embed = losses(json!({ "errors": {}, "message": "Boom." })).await;
    assert_eq!(embed.title.as_deref(), Some("Втрати ворога: помилка"));
    assert_eq!(embed.description.as_deref(), Some("Boom."));
}
