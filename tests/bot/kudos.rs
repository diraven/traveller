use std::env;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{TimeZone, Utc};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};
use traveller::handlers::kudos::kyiv_date;
use traveller::kudos::{BadgeError, KEYS, KUDOS_URL, Key, Tier, encode, fragment_of, open};
use traveller::site_card::SiteCards;
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::support::{HOME, Server, Test, World, command, embed, form, text, user, user_command};

/// A link signed with a key of our own, and that key.
fn signed(mut badge: Value) -> (String, [Key; 1]) {
    let pair = SigningKey::from_bytes(&[7; 32]);
    badge["k"] = "test-1".into();
    let link = encode(&badge).unwrap();
    let payload = fragment_of(&link).unwrap();
    let signature = URL_SAFE_NO_PAD.encode(pair.sign(payload.as_bytes()).to_bytes());
    let key = Key {
        id: "test-1".to_owned(),
        owner: "Tester".to_owned(),
        public_key: URL_SAFE_NO_PAD.encode(pair.verifying_key().to_bytes()),
    };
    (format!("{KUDOS_URL}#{payload}.{signature}"), [key])
}

#[test]
fn round_trips_a_badge() {
    let link = encode(&json!({ "t": "Fucking Řidič", "i": "🚗", "r": "epic", "to": "iva" }));
    let link = link.unwrap();
    assert!(link.starts_with("https://kudos.diraven.com/#1."));
    let opened = open(&link, &KEYS).unwrap();
    assert_eq!(opened.badge.title, "Fucking Řidič");
    assert_eq!(opened.badge.icon.as_deref(), Some("🚗"));
    assert_eq!(opened.badge.tier, Tier::Epic);
    assert_eq!(opened.badge.to.as_deref(), Some("iva"));
    assert_eq!(opened.issuer, None);
}

#[test]
fn opens_a_link_the_site_made() {
    let link = format!("{KUDOS_URL}#1.q1YqUbJSCkktLlHSUUqqVLJSSsksSixLzVOqBQA");
    let badge = open(&link, &KEYS).unwrap().badge;
    assert_eq!(badge.title, "Test");
    assert_eq!(badge.by.as_deref(), Some("diraven"));
}

#[test]
fn checks_signatures() {
    let (link, keys) = signed(json!({ "t": "Signed", "r": "unique" }));
    assert_eq!(
        open(&link, &keys).unwrap().issuer.as_deref(),
        Some("Tester")
    );
    assert_eq!(open(&link, &KEYS).unwrap_err(), BadgeError::UnknownKey);
    let (payload, _) = link.rsplit_once('.').unwrap();
    let forged = format!("{payload}.{}", "A".repeat(86));
    assert_eq!(open(&forged, &keys).unwrap_err(), BadgeError::BadSignature);
}

#[test]
fn refuses_broken_links() {
    let error = |link: &str| open(link, &KEYS).unwrap_err();
    let unsigned = encode(&json!({ "t": "Fake", "r": "unique" })).unwrap();
    assert_eq!(error(&unsigned), BadgeError::Unsigned);
    assert_eq!(error("https://example.com/"), BadgeError::BrokenLink);
    assert_eq!(error("#1.%%%"), BadgeError::BrokenLink);
    assert_eq!(error("#1"), BadgeError::BrokenLink);
    assert_eq!(error("#2.abc"), BadgeError::NewerVersion);
    assert_eq!(error(&"x".repeat(8001)), BadgeError::TooBig);
    // Cut short, but still valid base64.
    let whole = encode(&json!({ "t": "Whole", "d": "text" })).unwrap();
    assert_eq!(error(&whole[..whole.len() - 8]), BadgeError::BrokenLink);
}

#[test]
fn refuses_a_badge_that_inflates_too_far() {
    use std::io::Write;
    let mut encoder =
        flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    let bomb = json!({ "t": "x", "junk": "0".repeat(1_000_000) });
    encoder.write_all(bomb.to_string().as_bytes()).unwrap();
    let data = URL_SAFE_NO_PAD.encode(encoder.finish().unwrap());
    assert_eq!(
        open(&format!("#1.{data}"), &KEYS).unwrap_err(),
        BadgeError::TooBig
    );
}

#[test]
fn validates_fields() {
    let error = |badge: Value| encode(&badge).unwrap_err();
    assert_eq!(error(json!([])), BadgeError::BrokenLink);
    assert_eq!(error(json!({ "t": 1 })), BadgeError::BrokenLink);
    assert_eq!(error(json!({ "t": " " })), BadgeError::NoTitle);
    assert_eq!(error(json!({ "t": "x".repeat(61) })), BadgeError::TooLong);
    assert_eq!(error(json!({ "t": "x", "i": "abc" })), BadgeError::BadIcon);
    assert_eq!(error(json!({ "t": "x", "r": "epik" })), BadgeError::BadTier);
    assert_eq!(
        error(json!({ "t": "x", "on": "2026-13" })),
        BadgeError::BadDate
    );
    // One grapheme, however many code points it takes.
    assert!(encode(&json!({ "t": "x", "i": "👨‍👩‍👧‍👦" })).is_ok());
}

#[test]
fn dates_in_kyiv() {
    let late = Utc.with_ymd_and_hms(2026, 12, 14, 22, 30, 0).unwrap();
    assert_eq!(kyiv_date(late), "2026-12-15");
}

async fn home(world: World) -> Test {
    Test::offline(world, &[Server::new(HOME)]).await
}

fn iva() -> World {
    World {
        users: vec![user(2, "iva")],
        ..World::default()
    }
}

#[tokio::test]
async fn opens_the_form_from_the_command_and_the_menu() {
    let options = json!([{ "name": "member", "type": 6, "value": "2" }]);
    let member = user(2, "iva");
    let mut forms = Vec::new();
    for interaction in [
        command(0, "kudos", options, std::slice::from_ref(&member)),
        user_command(0, "Вручити досягнення", &member),
    ] {
        let test = home(World::default()).await;
        test.send(interaction).await.unwrap();
        forms.push(test.answer().await);
    }
    assert_eq!(forms[0], forms[1]);
    let (kind, form) = &forms[0];
    assert_eq!(*kind, 9);
    assert_eq!(form["custom_id"], "kudos:give:2");
    assert_eq!(form["title"], "Досягнення для User 2");
    let parts = form["components"].as_array().unwrap();
    let ids: Vec<&str> = parts
        .iter()
        .map(|part| text(&part["component"], "custom_id"))
        .collect();
    assert_eq!(ids, ["rarity", "icon", "", "title", "description"]);
    let tiers = parts[0]["component"]["options"].as_array().unwrap();
    assert!(tiers.iter().all(|tier| tier["value"] != "unique"));
    assert_eq!(
        tiers.iter().filter(|tier| tier["default"] == true).count(),
        1
    );
    assert_eq!(parts[1]["component"]["value"], "🏆");
}

#[tokio::test]
async fn cuts_a_long_name_in_the_forms_title() {
    let test = home(World::default()).await;
    let mut member = user(2, "iva");
    member["global_name"] = "x".repeat(32).into();
    test.send(user_command(0, "Вручити досягнення", &member))
        .await
        .unwrap();
    let title = test.answer().await.1["title"].as_str().unwrap().to_owned();
    assert_eq!(title.chars().count(), 45);
    assert!(title.ends_with('…'));
}

#[tokio::test]
async fn answers_a_bad_badge_privately() {
    let test = home(iva()).await;
    let sent = form("kudos:give:2", &[("title", "x"), ("icon", "abc")], None);
    test.send(sent).await.unwrap();
    let (kind, data) = test.answer().await;
    assert_eq!((kind, &data["flags"]), (4, &json!(64)));
    assert!(text(embed(&data), "description").contains("емодзі"));

    let test = home(World::default()).await;
    let (link, _) = signed(json!({ "t": "x" }));
    let options = json!([{ "name": "link", "type": 3, "value": link }]);
    test.send(command(0, "kudos_show", options, &[]))
        .await
        .unwrap();
    let (_, data) = test.answer().await;
    assert!(text(embed(&data), "description").contains("невідомим ключем"));
}

/// The kudos site as far as drawing goes: its SDK, a stylesheet and a card.
async fn site() -> MockServer {
    const SDK: &str = r#"export async function shelf(host, links, { lang }) {
        const root = host.attachShadow({ mode: "open" });
        const sheet = document.createElement("link");
        sheet.rel = "stylesheet";
        sheet.href = new URL("card.css", import.meta.url).href;
        const card = document.createElement("div");
        card.className = "badge";
        card.textContent = lang;
        root.append(sheet, card);
        return links.length;
    }"#;
    const CSS: &str = ".badge { height: 500px; border-radius: 40px; background: rgb(1, 2, 3); }";
    let site = MockServer::start().await;
    for (file, kind, body) in [
        ("/src/sdk.js", "text/javascript", SDK),
        ("/src/card.css", "text/css", CSS),
    ] {
        Mock::given(path(file))
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, kind))
            .mount(&site)
            .await;
    }
    site
}

/// The width and height of a PNG, which must have transparency.
fn png_size(png: &[u8]) -> (u32, u32) {
    assert_eq!(&png[1..4], b"PNG");
    assert_eq!(png[25], 6, "the PNG has an alpha channel");
    let number = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    (number(16), number(20))
}

/// Needs a Chromium: point CHROMIUM_PATH at one.
#[tokio::test]
async fn draws_a_card_with_the_sites_code() {
    let chromium = require!(env::var("CHROMIUM_PATH").ok());
    let site = site().await;
    let cards = SiteCards::new(chromium, format!("{}/", site.uri()));
    // Twice, as the browser stays open; taller than the page, at double scale.
    for _ in 0..2 {
        let card = cards.draw("link").await.unwrap();
        assert_eq!(png_size(&card), (880, 1000));
    }
    cards.close().await.unwrap();
    // And it starts again after closing.
    assert_eq!(png_size(&cards.draw("link").await.unwrap()), (880, 1000));
    cards.close().await.unwrap();
}

/// Draws on the real site, so it runs on demand: `cargo test -- --ignored`.
#[tokio::test]
#[ignore = "needs the network"]
async fn draws_a_card_on_the_real_site() {
    let chromium = require!(env::var("CHROMIUM_PATH").ok());
    let cards = SiteCards::new(chromium, KUDOS_URL);
    let link = encode(&json!({ "t": "Test", "r": "epic" })).unwrap();
    assert!(png_size(&cards.draw(&link).await.unwrap()).0 > 700);
    cards.close().await.unwrap();
}
