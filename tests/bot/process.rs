//! The whole bot against a stand-in for Discord's gateway: connecting, waiting
//! for the servers' data, and stopping on a signal.

use std::process::Command;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgConnectOptions;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};
use tokio_websockets::{CloseCode, Message, ServerBuilder, WebSocketStream};
use traveller::{bot, db};
use twilight_model::gateway::event::Event;
use twilight_model::id::Id;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::support::{APPLICATION, HOME, ME, Server, command, database, install_tls, user};

/// A signal reaches every bot in this process, so they run one at a time.
static ALONE: Mutex<()> = Mutex::const_new(());

const PATIENCE: Duration = Duration::from_secs(10);

fn start(discord: &MockServer, database: PgConnectOptions) -> JoinHandle<anyhow::Result<()>> {
    install_tls();
    let config = traveller::config::Config {
        discord_token: "test-token".to_owned(),
        database,
        sentry_dsn: None,
        release: None,
        chromium_path: "/nonexistent".to_owned(),
    };
    let client = twilight_http::Client::builder()
        .token("test-token".to_owned())
        .proxy(discord.address().to_string(), true)
        .ratelimiter(None)
        .build();
    tokio::spawn(bot::run(config, client))
}

fn terminate() {
    let me = std::process::id().to_string();
    let sent = Command::new("kill").args(["-TERM", &me]).status().unwrap();
    assert!(sent.success());
}

async fn finished(bot: JoinHandle<anyhow::Result<()>>) {
    timeout(PATIENCE, bot).await.unwrap().unwrap().unwrap();
}

/// The gateway's side of the connection.
struct Gateway {
    socket: WebSocketStream<TcpStream>,
    sequence: u64,
}

impl Gateway {
    async fn accept(listener: &TcpListener) -> Self {
        let (stream, _) = timeout(PATIENCE, listener.accept()).await.unwrap().unwrap();
        let (_, socket) = ServerBuilder::new().accept(stream).await.unwrap();
        let mut gateway = Self {
            socket,
            sequence: 0,
        };
        gateway
            .send(json!({ "op": 10, "d": { "heartbeat_interval": 40_000 } }))
            .await;
        gateway
    }

    async fn send(&mut self, payload: Value) {
        let message = Message::text(payload.to_string());
        self.socket.send(message).await.unwrap();
    }

    async fn event(&mut self, name: &str, data: Value) {
        self.sequence += 1;
        self.send(json!({ "op": 0, "t": name, "s": self.sequence, "d": data }))
            .await;
    }

    async fn next(&mut self) -> Message {
        let message = timeout(PATIENCE, self.socket.next()).await.unwrap();
        message.unwrap().unwrap()
    }

    /// Waits for the bot to log in, skipping heartbeats.
    async fn identified(&mut self) {
        loop {
            let message = self.next().await;
            let payload: Value = serde_json::from_str(message.as_text().unwrap()).unwrap();
            if payload["op"] == 2 {
                return;
            }
        }
    }

    async fn closed(&mut self) -> CloseCode {
        loop {
            if let Some((code, _)) = self.next().await.as_close() {
                return code;
            }
        }
    }
}

fn guild(id: u64) -> Value {
    let Event::GuildCreate(created) = Server::new(id).event() else {
        unreachable!()
    };
    serde_json::to_value(&*created).unwrap()
}

async fn stored(db: &PgPool) -> Vec<u64> {
    let mut ids: Vec<u64> = db::list_guild_ids(db)
        .await
        .unwrap()
        .into_iter()
        .map(Id::get)
        .collect();
    ids.sort_unstable();
    ids
}

async fn answers(discord: &MockServer) -> usize {
    let requests = discord.received_requests().await.unwrap();
    let is_answer = |path: &str| path.contains("/interactions/");
    requests.iter().filter(|r| is_answer(r.url.path())).count()
}

/// Waits until `check` holds.
async fn eventually(mut check: impl AsyncFnMut() -> bool) {
    let wait = async {
        while !check().await {
            sleep(Duration::from_millis(10)).await;
        }
    };
    timeout(PATIENCE, wait).await.expect("it happens in time");
}

#[tokio::test]
async fn waits_for_every_server_then_works_until_told_to_stop() {
    let db = require!(database().await);
    let _alone = ALONE.lock().await;
    // A server that removed the bot while it was offline.
    db::upsert_guild(&db, Id::new(70), "Gone").await.unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let discord = MockServer::start().await;
    let gateway = json!({
        "url": format!("ws://{}", listener.local_addr().unwrap()), "shards": 1,
        "session_start_limit":
            { "total": 1000, "remaining": 999, "reset_after": 0, "max_concurrency": 1 },
    });
    Mock::given(path("/api/v10/gateway/bot"))
        .respond_with(ResponseTemplate::new(200).set_body_json(gateway))
        .mount(&discord)
        .await;
    Mock::given(method("PUT"))
        .and(path_regex("/commands$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&discord)
        .await;
    Mock::given(path_regex("/interactions/"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&discord)
        .await;

    let bot = start(&discord, (*db.connect_options()).clone());
    let mut gateway = Gateway::accept(&listener).await;
    gateway.identified().await;
    let waiting = |id: u64| json!({ "id": id.to_string(), "unavailable": true });
    let ready = json!({
        "v": 10, "user": {
            "id": ME.to_string(), "username": "bot", "discriminator": "0", "avatar": null,
            "bot": true, "email": null, "mfa_enabled": false, "verified": true, "flags": 0,
        },
        "guilds": [waiting(HOME), waiting(2000)], "session_id": "session",
        "resume_gateway_url": format!("ws://{}", listener.local_addr().unwrap()),
        "application": { "id": APPLICATION.to_string(), "flags": 0 }, "shard": [0, 1],
    });
    gateway.event("READY", ready).await;
    gateway.event("GUILD_CREATE", guild(HOME)).await;
    let slap = command(
        0,
        "slap",
        json!([{ "name": "member", "type": 6, "value": "20" }]),
        &[user(20, "troll")],
    );
    gateway.event("INTERACTION_CREATE", slap).await;

    // One server is still missing, so everything waits for it.
    sleep(Duration::from_millis(200)).await;
    assert_eq!(answers(&discord).await, 0);
    assert_eq!(stored(&db).await, [70]);

    gateway.event("GUILD_CREATE", guild(2000)).await;
    eventually(async || answers(&discord).await == 1).await;
    eventually(async || stored(&db).await == [HOME, 2000]).await;

    // Servers joined and left later are followed too.
    gateway.event("GUILD_CREATE", guild(3000)).await;
    eventually(async || stored(&db).await == [HOME, 2000, 3000]).await;
    let left = json!({ "id": "2000" });
    gateway.event("GUILD_DELETE", left).await;
    eventually(async || stored(&db).await == [HOME, 3000]).await;

    terminate();
    assert_eq!(gateway.closed().await, CloseCode::NORMAL_CLOSURE);
    drop(gateway);
    finished(bot).await;
}

/// In a container an unhandled SIGTERM is ignored, so a bot stuck on its
/// database would have to be killed.
#[tokio::test]
async fn stops_while_still_starting() {
    let _alone = ALONE.lock().await;
    // A database that takes connections and never says a word.
    let silent = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = silent.local_addr().unwrap().port();
    let database = PgConnectOptions::new().host("127.0.0.1").port(port);
    let discord = MockServer::start().await;
    let bot = start(&discord, database);
    let _connection = timeout(PATIENCE, silent.accept()).await.unwrap().unwrap();
    terminate();
    finished(bot).await;
}
