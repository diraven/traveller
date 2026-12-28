//! A stand-in for Discord that the real REST client talks to over HTTP, so tests
//! assert on the requests the bot actually makes. Interactions and servers are
//! written as the JSON Discord sends.

use std::collections::HashSet;
use std::env;
use std::sync::{Arc, Mutex, Once};

use serde_json::{Value, json};
use sqlx::postgres::PgConnectOptions;
use sqlx::{AssertSqlSafe, PgPool};
use traveller::context::{Bot, Ctx};
use traveller::guilds::Guilds;
use traveller::site_card::SiteCards;
use traveller::{bot, migrate};
use twilight_model::application::interaction::Interaction;
use twilight_model::gateway::event::Event;
use twilight_model::gateway::payload::incoming::GuildCreate;
use twilight_model::id::Id;
use twilight_model::user::User;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

pub const ME: u64 = 999;
pub const APPLICATION: u64 = 888;
/// The server interactions come from.
pub const HOME: u64 = 1000;
pub const HOME_CHANNEL: u64 = 1001;
pub const BAN_MEMBERS: u64 = 1 << 2;
pub const ADMINISTRATOR: u64 = 1 << 3;
pub const VIEW_AUDIT_LOG: u64 = 1 << 7;
pub const MANAGE_ROLES: u64 = 1 << 28;

/// What Discord knows and how it behaves.
#[derive(Default)]
pub struct World {
    pub users: Vec<Value>,
    /// Users banned on every server.
    pub banned: HashSet<u64>,
    /// Channels the bot may not post in.
    pub muted: HashSet<u64>,
    /// Whether replies to messages are refused.
    pub replies_fail: bool,
    /// Whether posted messages are answered with something unreadable.
    pub garbled: bool,
    /// The status bans are answered with, 204 by default.
    pub ban_status: Option<u16>,
    /// The status role grants are answered with, 204 by default.
    pub role_status: Option<u16>,
    /// The message any message lookup finds.
    pub message: Option<Value>,
}

struct Discord(Arc<Mutex<World>>);

fn refusal(status: u16, code: u64) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({ "code": code, "message": "Refused" }))
}

impl Respond for Discord {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let world = self.0.lock().unwrap();
        let path = path(request);
        let parts: Vec<&str> = path.split('/').skip(1).collect();
        let id = |index: usize| parts[index].parse::<u64>().unwrap();
        let ok = |body: Value| ResponseTemplate::new(200).set_body_json(body);
        match (request.method.as_str(), parts[0], parts.last().copied()) {
            ("POST", "interactions", _) => ResponseTemplate::new(204),
            ("PATCH" | "POST", "webhooks", _) => ok(message(1, 1, json!([]))),
            ("GET", "users", _) => match world.users.iter().find(|user| user["id"] == parts[1]) {
                Some(user) => ok(user.clone()),
                None => refusal(404, 10013),
            },
            ("GET", "guilds", _) if parts[2] == "bans" => {
                if world.banned.contains(&id(3)) {
                    ok(json!({ "reason": null, "user": user(id(3), "banned") }))
                } else {
                    refusal(404, 10026)
                }
            }
            ("PUT", "guilds", _) if parts[2] == "bans" => match world.ban_status {
                Some(status) => refusal(status, 50013),
                None => ResponseTemplate::new(204),
            },
            ("PUT", "guilds", _) => match world.role_status {
                Some(status) => refusal(status, 50013),
                None => ResponseTemplate::new(204),
            },
            ("POST", "channels", Some("messages")) => {
                let is_reply = body(request).get("message_reference").is_some();
                if world.muted.contains(&id(1)) || (is_reply && world.replies_fail) {
                    refusal(403, 50013)
                } else if world.garbled {
                    ok(json!({ "surprise": true }))
                } else {
                    ok(message(77, id(1), json!([])))
                }
            }
            ("GET", "channels", _) if parts.len() == 4 => ok(world.message.clone().unwrap()),
            ("PATCH", "channels", _) => ok(world.message.clone().unwrap()),
            // Channels a server did not list do not exist.
            ("GET", "channels", _) => refusal(404, 10003),
            _ => refusal(400, 0),
        }
    }
}

fn path(request: &Request) -> String {
    request.url.path().trim_start_matches("/api/v10").to_owned()
}

/// A request's JSON, also when it came as a form with files.
fn body(request: &Request) -> Value {
    if let Ok(json) = serde_json::from_slice(&request.body) {
        return json;
    }
    let text = String::from_utf8_lossy(&request.body);
    text.lines()
        .find_map(|line| serde_json::from_str(line).ok())
        .unwrap_or_default()
}

pub fn user(id: u64, name: &str) -> Value {
    json!({
        "id": id.to_string(), "username": name, "global_name": format!("User {id}"),
        "discriminator": "0", "avatar": null, "public_flags": 0,
    })
}

pub fn user_model(id: u64, name: &str) -> User {
    serde_json::from_value(user(id, name)).unwrap()
}

pub fn message(id: u64, channel: u64, embeds: Value) -> Value {
    json!({
        "id": id.to_string(), "channel_id": channel.to_string(), "author": user(ME, "bot"),
        "content": "", "timestamp": "2026-12-28T10:00:00.000000+00:00", "edited_timestamp": null,
        "tts": false, "mention_everyone": false, "mentions": [], "mention_roles": [],
        "attachments": [], "embeds": embeds, "pinned": false, "type": 0, "components": [],
    })
}

pub struct Server {
    pub id: u64,
    pub name: &'static str,
    /// The permissions of the bot's role, `id + 2`, which sits at position 10.
    pub permissions: u64,
    /// Another role and its position.
    pub role: Option<(u64, i64)>,
}

impl Server {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            name: "Test Guild",
            permissions: 0,
            role: None,
        }
    }

    pub fn channel(&self) -> u64 {
        self.id + 1
    }

    /// The gateway event that describes it.
    pub fn event(&self) -> Event {
        let role = |id: u64, position: i64, permissions: u64| {
            json!({
                "id": id.to_string(), "name": "role", "position": position,
                "permissions": permissions.to_string(), "color": 0, "hoist": false,
                "managed": false, "mentionable": false, "flags": 0,
                "colors": { "primary_color": 0, "secondary_color": null, "tertiary_color": null },
            })
        };
        let mut roles = vec![role(self.id, 0, 0), role(self.id + 2, 10, self.permissions)];
        roles.extend(self.role.map(|(id, position)| role(id, position, 0)));
        let guild = json!({
            "id": self.id.to_string(), "name": self.name, "owner_id": "5", "unavailable": false,
            "roles": roles,
            "channels": [{
                "id": self.channel().to_string(), "type": 0, "name": "bans", "position": 0,
                "permission_overwrites": [],
            }],
            "members": [{
                "user": user(ME, "bot"), "roles": [(self.id + 2).to_string()], "deaf": false,
                "mute": false, "flags": 0, "joined_at": "2026-01-01T00:00:00.000000+00:00",
            }],
            "threads": [], "voice_states": [], "presences": [], "stage_instances": [],
            "emojis": [], "stickers": [], "features": [], "guild_scheduled_events": [],
            "afk_channel_id": null, "afk_timeout": 300, "application_id": null, "banner": null,
            "default_message_notifications": 0, "description": null, "discovery_splash": null,
            "explicit_content_filter": 0, "icon": null, "joined_at": "2026-01-01T00:00:00.000000+00:00",
            "large": false, "max_members": 100, "member_count": 1, "mfa_level": 0, "nsfw_level": 0,
            "preferred_locale": "uk", "premium_progress_bar_enabled": false,
            "premium_subscription_count": 0, "premium_tier": 0, "public_updates_channel_id": null,
            "rules_channel_id": null, "splash": null, "system_channel_flags": 0,
            "system_channel_id": null, "vanity_url_code": null, "verification_level": 0,
        });
        let created: GuildCreate = serde_json::from_value(guild).unwrap();
        Event::GuildCreate(Box::new(created))
    }
}

pub struct Test {
    pub ctx: Ctx,
    pub world: Arc<Mutex<World>>,
    discord: MockServer,
}

static TLS: Once = Once::new();

pub fn install_tls() {
    TLS.call_once(|| {
        let provider = rustls::crypto::aws_lc_rs::default_provider();
        provider.install_default().unwrap();
    });
}

impl Test {
    /// A bot in `servers`, without a database: queries fail.
    pub async fn offline(world: World, servers: &[Server]) -> Self {
        let nowhere = PgConnectOptions::new().host("127.0.0.1").port(1);
        Self::start(world, servers, PgPool::connect_lazy_with(nowhere)).await
    }

    /// A bot in `servers` with an empty database, or None when there is no
    /// server to create one on: set TEST_DATABASE_URL to one. Every test works in
    /// a schema of its own, so they can run at the same time.
    pub async fn new(world: World, servers: &[Server]) -> Option<Self> {
        Some(Self::start(world, servers, database().await?).await)
    }

    async fn start(world: World, servers: &[Server], db: PgPool) -> Self {
        install_tls();
        let world = Arc::new(Mutex::new(world));
        let discord = MockServer::start().await;
        Mock::given(any())
            .respond_with(Discord(world.clone()))
            .mount(&discord)
            .await;
        let guilds = Guilds::new(Id::new(ME));
        for server in servers {
            guilds.update(&server.event());
        }
        let ctx = Arc::new(Bot {
            discord: twilight_http::Client::builder()
                .token("test-token".to_owned())
                .proxy(discord.address().to_string(), true)
                .ratelimiter(None)
                .build(),
            db,
            guilds,
            cards: SiteCards::new("/nonexistent", "https://kudos.invalid/"),
            web: reqwest::Client::new(),
            me: Id::new(ME),
            application: Id::new(APPLICATION),
        });
        Self {
            ctx,
            world,
            discord,
        }
    }

    /// Hands the bot an interaction, as the gateway would.
    pub async fn send(&self, interaction: Value) -> anyhow::Result<()> {
        let interaction: Interaction = serde_json::from_value(interaction).unwrap();
        bot::answer(self.ctx.clone(), interaction).await
    }

    /// The bodies of requests so far whose method and path match.
    pub async fn requests(&self, method: &str, matches: impl Fn(&str) -> bool) -> Vec<Value> {
        let requests = self.discord.received_requests().await.unwrap();
        requests
            .iter()
            .filter(|request| request.method.as_str() == method && matches(&path(request)))
            .map(body)
            .collect()
    }

    /// The answers to the interaction, as (type, data).
    pub async fn answers(&self) -> Vec<(u64, Value)> {
        self.requests("POST", |path| path.starts_with("/interactions/"))
            .await
            .into_iter()
            .map(|body| (body["type"].as_u64().unwrap(), body["data"].clone()))
            .collect()
    }

    /// The one answer to the interaction.
    pub async fn answer(&self) -> (u64, Value) {
        let mut answers = self.answers().await;
        assert_eq!(answers.len(), 1, "an interaction is answered once");
        answers.remove(0)
    }

    /// The latest edit of the answer.
    pub async fn edit(&self) -> Value {
        let edits = self
            .requests("PATCH", |path| path.starts_with("/webhooks/"))
            .await;
        edits.last().expect("the answer was edited").clone()
    }

    /// Everything posted in a channel.
    pub async fn posted(&self, channel: u64) -> Vec<Value> {
        let wanted = format!("/channels/{channel}/messages");
        self.requests("POST", |path| path == wanted).await
    }

    /// The audit log reasons of the bans made on a server.
    pub async fn bans(&self, server: u64, user: u64) -> Vec<Option<String>> {
        let wanted = format!("/guilds/{server}/bans/{user}");
        self.reasons(&wanted).await
    }

    /// The audit log reasons of the PUT requests to a path.
    pub async fn reasons(&self, wanted: &str) -> Vec<Option<String>> {
        let requests = self.discord.received_requests().await.unwrap();
        requests
            .iter()
            .filter(|request| request.method.as_str() == "PUT" && path(request) == wanted)
            .map(|request| {
                let reason = request.headers.get("x-audit-log-reason")?;
                Some(percent_decode(reason.to_str().unwrap()))
            })
            .collect()
    }
}

fn percent_decode(text: &str) -> String {
    let mut bytes = Vec::new();
    let mut rest = text.as_bytes();
    while let [first, tail @ ..] = rest {
        if let (b'%', Some(hex)) = (first, tail.get(..2)) {
            let hex = std::str::from_utf8(hex).unwrap();
            bytes.push(u8::from_str_radix(hex, 16).unwrap());
            rest = &tail[2..];
        } else {
            bytes.push(*first);
            rest = tail;
        }
    }
    String::from_utf8(bytes).unwrap()
}

/// An empty database, migrated, in a schema of its own.
pub async fn database() -> Option<PgPool> {
    let Ok(url) = env::var("TEST_DATABASE_URL") else {
        eprintln!("Skipped: TEST_DATABASE_URL is not set.");
        return None;
    };
    let options: PgConnectOptions = url.parse().unwrap();
    let schema = format!("test_{:x}", rand::random::<u64>());
    let admin = PgPool::connect_with(options.clone()).await.unwrap();
    sqlx::query(AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
    let db = PgPool::connect_lazy_with(options.options([("search_path", schema)]));
    migrate::migrate(&db).await.unwrap();
    Some(db)
}

/// An interaction from user 1, holding `permissions`, on the home server.
fn interaction(kind: u64, permissions: u64, data: Value) -> Value {
    json!({
        "id": "500", "application_id": APPLICATION.to_string(), "token": "token", "type": kind,
        "version": 1, "guild_id": HOME.to_string(), "channel_id": HOME_CHANNEL.to_string(),
        "locale": "uk", "guild_locale": "uk", "entitlements": [], "attachment_size_limit": 1000,
        "authorizing_integration_owners": { "0": HOME.to_string() }, "context": 0,
        "app_permissions": "0", "data": data,
        "member": {
            "user": user(1, "mod"), "roles": [], "permissions": permissions.to_string(),
            "deaf": false, "mute": false, "flags": 0, "pending": false,
            "joined_at": "2026-01-01T00:00:00.000000+00:00",
        },
    })
}

/// A slash command; users in `users` can be picked in its options.
pub fn command(permissions: u64, name: &str, options: Value, users: &[Value]) -> Value {
    interaction(
        2,
        permissions,
        json!({ "id": "600", "type": 1, "name": name, "options": options, "resolved": resolved(users) }),
    )
}

/// A slash command's subcommand.
pub fn subcommand(
    permissions: u64,
    name: &str,
    subcommand: &str,
    options: Value,
    users: &[Value],
) -> Value {
    let options = json!([{ "name": subcommand, "type": 1, "options": options }]);
    command(permissions, name, options, users)
}

/// A command from a user's "Apps" menu.
pub fn user_command(permissions: u64, name: &str, target: &Value) -> Value {
    interaction(
        2,
        permissions,
        json!({
            "id": "600", "type": 2, "name": name, "target_id": target["id"],
            "resolved": resolved(std::slice::from_ref(target)),
        }),
    )
}

fn resolved(users: &[Value]) -> Value {
    let users: serde_json::Map<String, Value> = users
        .iter()
        .map(|user| (user["id"].as_str().unwrap().to_owned(), user.clone()))
        .collect();
    json!({ "users": users })
}

/// A click on a button of a message with `embeds`.
pub fn click(permissions: u64, custom_id: &str, disabled: bool, embeds: Value) -> Value {
    let mut message = message(77, HOME_CHANNEL, embeds);
    message["components"] = json!([{ "type": 1, "components": [
        { "type": 2, "style": 4, "label": "x", "custom_id": custom_id, "disabled": disabled },
    ]}]);
    let mut click = interaction(
        3,
        permissions,
        json!({ "component_type": 2, "custom_id": custom_id }),
    );
    click["message"] = message;
    click
}

/// A sent form with these text fields, and rarity picked if any.
pub fn form(custom_id: &str, fields: &[(&str, &str)], rarity: Option<&str>) -> Value {
    let mut components: Vec<Value> = vec![json!({ "type": 18, "id": 1, "component": {
        "type": 3, "id": 2, "custom_id": "rarity",
        "values": rarity.into_iter().collect::<Vec<_>>(),
    }})];
    components.push(json!({ "type": 10, "id": 3 }));
    components.extend(fields.iter().map(|(name, value)| {
        json!({ "type": 18, "id": 4, "component":
            { "type": 4, "id": 5, "custom_id": name, "value": value } })
    }));
    interaction(
        5,
        0,
        json!({ "custom_id": custom_id, "components": components }),
    )
}

/// The first embed of a payload.
pub fn embed(payload: &Value) -> &Value {
    let embed = &payload["embeds"][0];
    assert!(embed.is_object(), "the payload carries an embed: {payload}");
    embed
}

pub fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// Whether every button of a payload is disabled.
pub fn all_disabled(payload: &Value) -> bool {
    let buttons = payload["components"][0]["components"].as_array().unwrap();
    !buttons.is_empty() && buttons.iter().all(|button| button["disabled"] == true)
}
