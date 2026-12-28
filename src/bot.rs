//! The bot process: connects to the Discord gateway, applies pending database
//! migrations, and routes interactions and audit log events to handlers.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, bail};
use futures_util::StreamExt as _;
use sqlx::PgPool;
use tokio::signal::unix::{SignalKind, signal};
use tokio::time::{Instant, sleep_until, timeout};
use twilight_gateway::{
    CloseFrame, ConfigBuilder, EventTypeFlags, Intents, Message, Shard, ShardId, StreamExt as _,
};
use twilight_model::application::command::CommandType;
use twilight_model::application::interaction::{Interaction as ApiInteraction, InteractionData};
use twilight_model::channel::message::component::ComponentType;
use twilight_model::gateway::event::Event;
use twilight_model::gateway::payload::incoming::Ready;
use twilight_model::id::{Id, marker::GuildMarker};

use crate::config::Config;
use crate::context::{Bot, Ctx};
use crate::discord::{call, user_facing_message};
use crate::guilds::{Guilds, Membership};
use crate::handlers::bans_sharing::{self, confirm, share};
use crate::handlers::{faq, kudos, rusni_pyzda, slap, verification};
use crate::interaction::{Interaction, ephemeral_error};
use crate::kudos::KUDOS_URL;
use crate::migrate::migrate;
use crate::site_card::SiteCards;
use crate::{commands, db, errors};

/// How long to wait for the next server's data at startup before going on
/// without the rest: a server in an outage may not send any.
const GUILD_TIMEOUT: Duration = Duration::from_secs(15);

/// How long to wait for Discord to confirm that the connection closes.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);

const EVENTS: EventTypeFlags = EventTypeFlags::READY
    .union(EventTypeFlags::INTERACTION_CREATE)
    .union(EventTypeFlags::GUILD_AUDIT_LOG_ENTRY_CREATE)
    .union(EventTypeFlags::GUILD_CREATE)
    .union(EventTypeFlags::GUILD_UPDATE)
    .union(EventTypeFlags::GUILD_DELETE)
    .union(EventTypeFlags::ROLE_CREATE)
    .union(EventTypeFlags::ROLE_UPDATE)
    .union(EventTypeFlags::ROLE_DELETE)
    .union(EventTypeFlags::MEMBER_UPDATE)
    .union(EventTypeFlags::CHANNEL_CREATE)
    .union(EventTypeFlags::CHANNEL_UPDATE)
    .union(EventTypeFlags::CHANNEL_DELETE);

/// Runs the bot until the host asks it to stop. An error means it has nothing to
/// offer: exiting lets the container back off and retry.
pub async fn run(config: Config, discord: twilight_http::Client) -> Result<()> {
    // Before anything that can take long: in a container the bot is process 1,
    // which ignores the signals it does not handle.
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let stopped = async {
        let name = tokio::select! {
            _ = terminate.recv() => "SIGTERM",
            _ = interrupt.recv() => "SIGINT",
        };
        println!("Received {name}, shutting down.");
    };
    tokio::pin!(stopped);

    let (ctx, mut shard, ready) = tokio::select! {
        connected = connect(config, discord) => connected?,
        () = &mut stopped => return Ok(()),
    };
    tokio::select! {
        result = listen(&ctx, &mut shard, &ready) => match result? {},
        () = &mut stopped => {}
    }

    // Neither may keep the rest from closing.
    let _ = timeout(CLOSE_TIMEOUT, close(&mut shard)).await;
    if let Err(error) = ctx.cards.close().await {
        errors::log(&error);
    }
    ctx.db.close().await;
    Ok(())
}

/// Tells Discord that the bot is leaving, so that it shows as offline at once.
async fn close(shard: &mut Shard) {
    shard.close(CloseFrame::NORMAL);
    // The frame goes out only while the connection is being read.
    while let Some(message) = shard.next().await {
        if matches!(message, Ok(Message::Close(_))) {
            break;
        }
    }
}

/// Migrates the database and logs in.
async fn connect(config: Config, discord: twilight_http::Client) -> Result<(Ctx, Shard, Ready)> {
    let db = PgPool::connect_lazy_with(config.database);
    let applied = migrate(&db).await?;
    if !applied.is_empty() {
        println!("Applied migrations: {}", applied.join(", "));
    }

    let gateway = call(|| discord.gateway().authed()).await?.model().await?;
    let mut shard = Shard::with_config(
        ShardId::ONE,
        // Guild moderation is what makes Discord send audit log entries, which is
        // how bans are noticed in the first place.
        ConfigBuilder::new(
            config.discord_token,
            Intents::GUILDS | Intents::GUILD_MODERATION,
        )
        .proxy_url(gateway.url)
        .build(),
    );

    let ready = next_ready(&mut shard).await?;
    let ctx: Ctx = Arc::new(Bot {
        discord,
        db,
        guilds: Guilds::new(ready.user.id),
        cards: SiteCards::new(config.chromium_path, KUDOS_URL),
        web: reqwest::Client::builder()
            .user_agent(concat!("traveller/", env!("CARGO_PKG_VERSION")))
            .build()?,
        me: ready.user.id,
        application: ready.application.id,
    });
    Ok((ctx, shard, ready))
}

async fn next_event(shard: &mut Shard) -> Result<Event> {
    loop {
        match shard.next_event(EVENTS).await {
            Some(Ok(event)) => return Ok(event),
            // The connection recovers by itself, or ends for good below.
            Some(Err(error)) => errors::capture(&error.into()),
            None => bail!("Discord closed the gateway connection for good."),
        }
    }
}

async fn next_ready(shard: &mut Shard) -> Result<Ready> {
    loop {
        if let Event::Ready(ready) = next_event(shard).await? {
            return Ok(ready);
        }
    }
}

/// Follows the gateway: first until every server's data has arrived, holding
/// back what needs it, then for as long as the connection lasts.
async fn listen(ctx: &Ctx, shard: &mut Shard, ready: &Ready) -> Result<std::convert::Infallible> {
    let mut awaited: HashSet<Id<GuildMarker>> = ready.guilds.iter().map(|guild| guild.id).collect();
    for id in &awaited {
        ctx.guilds.expect(*id);
    }
    let mut held = Vec::new();
    let mut deadline = Instant::now() + GUILD_TIMEOUT;
    while !awaited.is_empty() {
        let event = tokio::select! {
            event = next_event(shard) => event?,
            () = sleep_until(deadline) => break,
        };
        let arrived = match &event {
            Event::GuildCreate(created) => Some(created.id()),
            Event::GuildDelete(deleted) => Some(deleted.id),
            _ => None,
        };
        if arrived.is_some_and(|id| awaited.remove(&id)) {
            deadline = Instant::now() + GUILD_TIMEOUT;
        }
        // What changed is stored below, all at once.
        ctx.guilds.update(&event);
        held.push(event);
    }

    println!(
        "Logged in as {}, {} guilds.",
        ready.user.name,
        ctx.guilds.len()
    );
    spawn(set_up(ctx.clone()));
    for event in held {
        handle(ctx, event);
    }
    loop {
        let event = next_event(shard).await?;
        if let Some(change) = ctx.guilds.update(&event) {
            spawn(store(ctx.clone(), change));
        }
        handle(ctx, event);
    }
}

/// Runs work on its own, so the gateway is never kept waiting.
fn spawn(work: impl Future<Output = Result<()>> + Send + 'static) {
    tokio::spawn(async move {
        if let Err(error) = work.await {
            errors::capture(&error);
        }
    });
}

async fn set_up(ctx: Ctx) -> Result<()> {
    ctx.guilds.reconcile(&ctx.db).await?;
    let commands = commands::all();
    let client = ctx.discord.interaction(ctx.application);
    let registered = call(|| client.set_global_commands(&commands))
        .await?
        .models()
        .await?;
    println!("Registered {} commands.", registered.len());
    Ok(())
}

async fn store(ctx: Ctx, change: Membership) -> Result<()> {
    match change {
        Membership::Joined(id, name) => db::upsert_guild(&ctx.db, id, &name).await,
        Membership::Left(id) => db::delete_guild(&ctx.db, id).await,
    }
}

fn handle(ctx: &Ctx, event: Event) {
    let ctx = ctx.clone();
    match event {
        Event::InteractionCreate(interaction) => {
            spawn(async move { answer(ctx, interaction.0).await });
        }
        Event::GuildAuditLogEntryCreate(entry) => {
            spawn(async move { confirm::on_audit_log_entry(&ctx, entry.0).await });
        }
        _ => {}
    }
}

/// Handles an interaction, telling the user when that fails.
pub async fn answer(ctx: Ctx, interaction: ApiInteraction) -> Result<()> {
    let Some(interaction) = Interaction::new(ctx, interaction) else {
        return Ok(());
    };
    if let Err(error) = dispatch(&interaction).await {
        errors::capture(&error);
        interaction.report(user_facing_message(&error)).await?;
    }
    Ok(())
}

async fn dispatch(interaction: &Interaction) -> Result<()> {
    match &interaction.data {
        InteractionData::ApplicationCommand(command) => {
            match (command.kind, command.name.as_str()) {
                (CommandType::ChatInput, commands::FAQ) => faq::faq(interaction).await,
                (CommandType::ChatInput, commands::SLAP) => slap::slap(interaction).await,
                (CommandType::ChatInput, commands::RUSNI_PYZDA) => {
                    rusni_pyzda::rusni_pyzda(interaction).await
                }
                (CommandType::ChatInput, commands::VERIFICATION) => {
                    verification::verification(interaction).await
                }
                (CommandType::ChatInput, commands::VERIFY) => {
                    verification::verify(interaction).await
                }
                (CommandType::ChatInput, commands::BANS_SHARING) => {
                    bans_sharing::bans_sharing(interaction).await
                }
                (CommandType::ChatInput, commands::KUDOS_GIVE) => kudos::give(interaction).await,
                (CommandType::ChatInput, commands::KUDOS_SHOW) => kudos::show(interaction).await,
                (CommandType::User, commands::SHARE_BAN_USER) => {
                    bans_sharing::share_ban_user(interaction).await
                }
                (CommandType::User, commands::KUDOS_GIVE_USER) => {
                    kudos::give_user(interaction).await
                }
                _ => Ok(()),
            }
        }
        InteractionData::ModalSubmit(form) if form.custom_id.starts_with(kudos::FORM_PREFIX) => {
            kudos::submit(interaction).await
        }
        InteractionData::MessageComponent(component)
            if component.component_type == ComponentType::Button =>
        {
            match component.custom_id.as_str() {
                share::BAN_BUTTON => bans_sharing::ban_button(interaction).await,
                share::SKIP_BUTTON => bans_sharing::skip_button(interaction).await,
                confirm::SHARE_BUTTON => confirm::share_button(interaction).await,
                confirm::NO_SHARE_BUTTON => confirm::no_share_button(interaction).await,
                // Notices posted by the first bot carry custom ids nothing answers
                // any more. Say so, rather than leaving the moderator with
                // Discord's bare "interaction failed".
                _ => {
                    interaction
                        .reply(ephemeral_error(
                            "Кнопка більше не працює",
                            "Це сповіщення залишилося від попередньої версії бота. Скористайтеся `/bans_sharing share`.",
                        ))
                        .await
                }
            }
        }
        _ => Ok(()),
    }
}
