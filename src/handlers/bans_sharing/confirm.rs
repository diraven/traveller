//! The origin side of ban sharing: the bot watches the audit log, and when a
//! moderator bans someone it asks in that server's notification channel whether
//! to pass the ban on. Nothing leaves the server until someone confirms.

use std::time::Duration;

use anyhow::{Result, bail};
use twilight_model::channel::Message;
use twilight_model::channel::message::component::Component;
use twilight_model::channel::message::embed::Embed;
use twilight_model::guild::Permissions;
use twilight_model::guild::audit_log::{AuditLogEntry, AuditLogEventType};
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, MessageMarker},
};

use super::share::{
    ACTOR_ID_FIELD, Ban, Reach, TARGET_ID_FIELD, ban_embed, decision_buttons, embed_reason,
    embed_user, fan_out, footer_text, post_command, post_notice,
};
use crate::context::{Bot, Ctx};
use crate::db;
use crate::discord::{call, empty_embed, user_mention, with_description};
use crate::errors;
use crate::interaction::{Interaction, Payload, ephemeral_error};

pub const SHARE_BUTTON: &str = "bans_sharing:share";
pub const NO_SHARE_BUTTON: &str = "bans_sharing:no_share";

/// How long the prompt stays actionable before it marks itself ignored.
const PROMPT_TIMEOUT: Duration = Duration::from_hours(24);

fn confirm_buttons(disabled: bool) -> Vec<Component> {
    decision_buttons(
        ("Поширити на інші сервери", SHARE_BUTTON),
        ("Не поширювати", NO_SHARE_BUTTON),
        disabled,
    )
}

/// Asks the origin server whether to share a ban it just saw in its audit log.
///
/// The ban is marked seen as soon as the prompt goes up: one prompt per banned
/// user across the whole network.
pub async fn prompt_to_share(ctx: &Ctx, ban: &Ban) -> Result<()> {
    // Read the configuration before claiming: a server with no notification
    // channel must leave the ban unclaimed, so another server banning the same
    // user still gets its own prompt.
    let settings = db::get_guild(&ctx.db, ban.guild_id).await?;
    let Some(channel_id) = settings.bans_sharing_channel_id else {
        return Ok(());
    };
    if !ctx.is_sendable(ban.guild_id, channel_id).await? {
        bail!(
            "Channel {channel_id} in guild {} is gone or cannot be posted to.",
            ban.guild_id
        );
    }

    // The claim is the deduplication: whoever inserts the row owns this ban.
    if !db::claim_ban(&ctx.db, ban.target.id, ban.actor.id, ban.reason.as_deref()).await? {
        return Ok(());
    }

    let embed = Embed {
        footer: Some(footer_text(
            "Для застосування бану вручну, скористайтеся командою нижче.",
        )),
        ..ban_embed(ban, "Новий бан на цьому сервері")
    };
    let prompt = match post_notice(ctx, channel_id, &embed, &confirm_buttons(false)).await {
        Ok(prompt) => prompt,
        Err(error) => {
            // Nobody was told, so the ban has to stay shareable - otherwise it is
            // marked seen network-wide and silently disappears. Missing Send
            // Messages or Embed Links on the notification channel lands here.
            db::release_ban(&ctx.db, ban.target.id).await?;
            return Err(error);
        }
    };
    post_command(ctx, prompt, ban).await;
    let Some(message) = prompt.id else {
        return Ok(());
    };

    // A restart drops the timer, which leaves the buttons live rather than
    // breaking them - they carry all their state in the embed.
    let ctx = ctx.clone();
    tokio::spawn(async move {
        tokio::time::sleep(PROMPT_TIMEOUT).await;
        if let Err(error) = expire_prompt(&ctx, channel_id, message).await {
            errors::log(&error);
        }
    });
    Ok(())
}

/// Marks a prompt nobody answered as ignored.
pub async fn expire_prompt(
    bot: &Bot,
    channel: Id<ChannelMarker>,
    message: Id<MessageMarker>,
) -> Result<()> {
    let prompt: Message = call(|| bot.discord.message(channel, message))
        .await?
        .model()
        .await?;
    // A description means a moderator already decided.
    let Some(embed) = prompt.embeds.first().filter(|embed| !is_answered(embed)) else {
        return Ok(());
    };
    let embeds = [with_description(embed, "**Статус:** проігноровано")];
    let components = confirm_buttons(true);
    call(|| {
        bot.discord
            .update_message(channel, message)
            .embeds(Some(&embeds))
            .components(Some(&components))
    })
    .await?;
    Ok(())
}

/// A status line in the description means the prompt has already been answered,
/// by another moderator or by the expiry timer. Discord leaves stale buttons
/// clickable, so both handlers check before acting.
fn is_answered(embed: &Embed) -> bool {
    embed
        .description
        .as_ref()
        .is_some_and(|text| !text.is_empty())
}

fn already_answered() -> Payload {
    ephemeral_error("Помилка", "Цей бан вже опрацьовано.")
}

/// Rebuilds the ban an embed describes, so buttons need no stored state.
async fn ban_from_embed(interaction: &Interaction, embed: &Embed) -> Option<Ban> {
    let actor = embed_user(embed, ACTOR_ID_FIELD)?;
    let target = embed_user(embed, TARGET_ID_FIELD)?;
    // Either account may have been deleted since the notice went up, and by now
    // the interaction is already acknowledged: report it as a status rather than
    // failing and leaving the notice stuck mid-share.
    match tokio::try_join!(interaction.ctx.user(actor), interaction.ctx.user(target)) {
        // The fan-out is attributed to the guild the button was clicked in, never
        // the one named in the embed: embeds are editable in principle, the
        // interaction's guild is signed by Discord.
        Ok((actor, target)) => Some(Ban {
            guild_id: interaction.guild_id,
            guild_name: interaction.guild_name.clone(),
            actor,
            target,
            reason: embed_reason(embed).map(str::to_owned),
        }),
        Err(error) => {
            errors::log(&error);
            None
        }
    }
}

pub async fn share_button(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::BAN_MEMBERS) {
        return interaction.refuse().await;
    }
    // The banned user's id is what the claim is keyed by, so without it there is
    // nothing to share and nothing to release.
    let Some((embed, target)) = interaction
        .message_embed()
        .and_then(|embed| Some((embed, embed_user(embed, TARGET_ID_FIELD)?)))
    else {
        return interaction
            .reply(ephemeral_error(
                "Помилка",
                "Повідомлення не містить даних бану.",
            ))
            .await;
    };
    if is_answered(embed) {
        return interaction.reply(already_answered()).await;
    }

    let db = &interaction.ctx.db;
    let moderator = user_mention(interaction.user.id);
    let status = |text: String| {
        Payload::from(with_description(embed, format!("**Статус:** {text}")))
            .with_components(confirm_buttons(true))
    };
    // Acknowledged first, and with the buttons disabled: resolving the users
    // below needs REST calls that can outlast the three-second deadline, and a
    // live button in the meantime would let a second moderator share twice.
    interaction
        .update(status(format!("поширюється модератором {moderator}")))
        .await?;

    let Some(ban) = ban_from_embed(interaction, embed).await else {
        // Nobody was notified, and the lookup may simply have been a transient
        // REST failure, so the claim taken when the prompt went up goes back.
        interaction
            .edit_reply(status(
                "не вдалося поширити, дані бану неповні. Спробуйте `/bans_sharing share`."
                    .to_owned(),
            ))
            .await?;
        return db::release_ban(db, target).await;
    };

    match fan_out(&interaction.ctx, &ban).await {
        Ok(Reach { delivered, total }) => {
            interaction
                .edit_reply(status(format!(
                    "поширено на {delivered} з {total} серверів модератором {moderator}"
                )))
                .await
        }
        Err(error) => {
            // Nothing was sent anywhere. Say so on the prompt first, since that
            // cannot fail for the same reason, then release the claim so
            // `/bans_sharing share` can retry. Without either the prompt stays
            // "поширюється" forever with nobody notified.
            interaction
                .edit_reply(status(
                    "не вдалося поширити. Спробуйте `/bans_sharing share`.".to_owned(),
                ))
                .await?;
            db::release_ban(db, target).await?;
            Err(error)
        }
    }
}

pub async fn no_share_button(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::BAN_MEMBERS) {
        return interaction.refuse().await;
    }
    let embed = interaction
        .message_embed()
        .cloned()
        .unwrap_or_else(empty_embed);
    if is_answered(&embed) {
        return interaction.reply(already_answered()).await;
    }
    let status = format!(
        "**Статус:** проігноровано модератором {}",
        user_mention(interaction.user.id)
    );
    interaction
        .update(
            Payload::from(with_description(&embed, status)).with_components(confirm_buttons(true)),
        )
        .await
}

/// Handles an audit log entry. Requires the View Audit Log permission and the
/// guild moderation intent; without them Discord simply never sends the event.
pub async fn on_audit_log_entry(ctx: &Ctx, entry: AuditLogEntry) -> Result<()> {
    if entry.action_type != AuditLogEventType::MemberBanAdd {
        return Ok(());
    }
    let (Some(guild_id), Some(actor), Some(target)) =
        (entry.guild_id, entry.user_id, entry.target_id)
    else {
        return Ok(());
    };
    // Bans the bot itself applied are echoes of a share, not new bans.
    if actor == ctx.me {
        return Ok(());
    }
    let Some(guild) = ctx.guilds.get(guild_id) else {
        return Ok(());
    };

    let (actor, target) = tokio::try_join!(ctx.user(actor), ctx.user(target.cast()))?;
    let ban = Ban {
        guild_id,
        guild_name: guild.name.unwrap_or_default(),
        actor,
        target,
        reason: entry.reason,
    };
    prompt_to_share(ctx, &ban).await
}
