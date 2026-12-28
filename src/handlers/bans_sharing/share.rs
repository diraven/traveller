//! The ban notice embed and the fan-out to participating servers.
//!
//! Everything a button needs is carried in the embed's fields, so no state is
//! kept between posting a notice and someone clicking it. That also means the
//! buttons keep working across a restart.

use anyhow::{Context as _, Result, bail};
use serde::Deserialize;
use twilight_http::request::AuditLogReason;
use twilight_model::channel::message::MessageFlags;
use twilight_model::channel::message::component::{Button, ButtonStyle, Component};
use twilight_model::channel::message::embed::{Embed, EmbedField, EmbedFooter, EmbedThumbnail};
use twilight_model::guild::Permissions;
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
};
use twilight_model::user::User;

use crate::context::Bot;
use crate::db;
use crate::discord::{
    action_row, avatar_url, button, call, display_name, empty_embed, user_mention,
};
use crate::errors;

pub const BAN_BUTTON: &str = "bans_sharing:ban";
pub const SKIP_BUTTON: &str = "bans_sharing:skip";

pub const BANNED_FIELD: &str = "Забанений";
const GUILD_ID_FIELD: &str = "guild_id";
pub const ACTOR_ID_FIELD: &str = "actor_id";
pub const TARGET_ID_FIELD: &str = "target_id";
pub const REASON_FIELD: &str = "reason";

/// Embed field values cannot be empty, so an absent reason needs a stand-in.
/// The zero-width space renders as nothing and cannot be typed by a moderator,
/// so a literal reason never collides with it.
pub const NO_REASON: &str = "\u{200b}";

#[derive(Clone, Debug)]
pub struct Ban {
    pub guild_id: Id<GuildMarker>,
    pub guild_name: String,
    pub actor: User,
    pub target: User,
    pub reason: Option<String>,
}

pub fn ban_embed(ban: &Ban, title: &str) -> Embed {
    let field = |name: &str, value: String| EmbedField {
        inline: false,
        name: name.to_owned(),
        value,
    };
    let reason = ban.reason.as_deref().filter(|reason| !reason.is_empty());
    Embed {
        title: Some(title.to_owned()),
        fields: vec![
            field("Сервер", ban.guild_name.clone()),
            field(
                "Модератор",
                format!("{} '{}'", display_name(&ban.actor), ban.actor.name),
            ),
            field(
                BANNED_FIELD,
                format!(
                    "{} '{}' '{}'",
                    user_mention(ban.target.id),
                    display_name(&ban.target),
                    ban.target.name
                ),
            ),
            field(GUILD_ID_FIELD, ban.guild_id.to_string()),
            field(ACTOR_ID_FIELD, ban.actor.id.to_string()),
            field(TARGET_ID_FIELD, ban.target.id.to_string()),
            field(REASON_FIELD, reason.unwrap_or(NO_REASON).to_owned()),
        ],
        thumbnail: avatar_url(&ban.target).map(|url| EmbedThumbnail {
            height: None,
            proxy_url: None,
            url,
            width: None,
        }),
        ..empty_embed()
    }
}

pub fn embed_field<'a>(embed: &'a Embed, name: &str) -> Option<&'a str> {
    embed
        .fields
        .iter()
        .find(|field| field.name == name)
        .map(|field| field.value.as_str())
}

pub fn embed_user(embed: &Embed, name: &str) -> Option<Id<UserMarker>> {
    embed_field(embed, name)?.parse().ok()
}

/// The reason as stored in an embed, mapping the stand-in back to nothing.
pub fn embed_reason(embed: &Embed) -> Option<&str> {
    embed_field(embed, REASON_FIELD).filter(|reason| *reason != NO_REASON)
}

pub fn ban_buttons(disabled: bool) -> Vec<Component> {
    decision_buttons(
        ("Теж забанити", BAN_BUTTON),
        ("Ігнорувати", SKIP_BUTTON),
        disabled,
    )
}

/// A red button to act and a grey one not to, each a label and a custom id.
pub fn decision_buttons(act: (&str, &str), skip: (&str, &str), disabled: bool) -> Vec<Component> {
    let decision = |style, (label, custom_id): (&str, &str)| Button {
        custom_id: Some(custom_id.to_owned()),
        disabled,
        ..button(style, label)
    };
    action_row([
        decision(ButtonStyle::Danger, act),
        decision(ButtonStyle::Secondary, skip),
    ])
}

pub fn ban_command_text(target: Id<UserMarker>, reason: Option<&str>) -> String {
    // `delete_messages` is left empty on purpose: its values depend on the
    // moderator's interface language.
    let reason = match reason {
        Some(reason) if !reason.is_empty() => format!(" reason: {reason}"),
        _ => String::new(),
    };
    format!("/ban user:{target} delete_messages:{reason}")
}

/// A message the bot posted.
#[derive(Clone, Copy, Debug)]
pub struct Posted {
    pub channel: Id<ChannelMarker>,
    /// None when Discord took the message but its answer could not be read.
    pub id: Option<Id<MessageMarker>>,
}

/// Posts a notice, naming the banned user in its text so that it reads in
/// notifications too. An error means that it was not posted: callers let the
/// ban be shared again then, so an unreadable answer is not one.
pub async fn post_notice(
    bot: &Bot,
    channel: Id<ChannelMarker>,
    embed: &Embed,
    components: &[Component],
) -> Result<Posted> {
    let embeds = std::slice::from_ref(embed);
    let response = call(|| {
        let mut request = bot.discord.create_message(channel).embeds(embeds);
        if let Some(content) = embed_field(embed, BANNED_FIELD) {
            request = request.content(content);
        }
        if !components.is_empty() {
            request = request.components(components);
        }
        request
    })
    .await?;
    let id = async {
        #[derive(Deserialize)]
        struct Answer {
            id: Id<MessageMarker>,
        }
        let answer: Answer = serde_json::from_slice(&response.bytes().await?)?;
        anyhow::Ok(answer.id)
    }
    .await
    .context("Could not read Discord's answer to a posted notice")
    .inspect_err(errors::log)
    .ok();
    Ok(Posted { channel, id })
}

/// Replies to a notice with the copy-pasteable ban command. The notice is what
/// matters, and it is already posted, so failing here - Read Message History is
/// missing, say - is only logged.
pub async fn post_command(bot: &Bot, notice: Posted, ban: &Ban) {
    let Some(id) = notice.id else { return };
    let command = ban_command_text(ban.target.id, ban.reason.as_deref());
    let posted = call(|| {
        bot.discord
            .create_message(notice.channel)
            .reply(id)
            .content(&command)
            .flags(MessageFlags::SUPPRESS_EMBEDS)
    })
    .await;
    if let Err(error) = posted {
        errors::log(&error);
    }
}

pub async fn apply_ban(
    bot: &Bot,
    guild: Id<GuildMarker>,
    target: Id<UserMarker>,
    reason: Option<&str>,
) -> Result<()> {
    call(|| {
        let request = bot.discord.create_ban(guild, target);
        match reason {
            Some(reason) => request.reason(reason),
            None => request,
        }
    })
    .await?;
    Ok(())
}

/// Posts the ban to one participating server. Servers where the bot lacks Ban
/// Members get the copy-pasteable command instead of buttons that could only
/// fail.
async fn notify_guild(bot: &Bot, ban: &Ban, destination: db::BansSharingChannel) -> Result<()> {
    let db::BansSharingChannel {
        guild_id,
        channel_id,
    } = destination;
    let guild = bot.guild(guild_id)?;
    if !bot.is_sendable(guild_id, channel_id).await? {
        bail!("Channel {channel_id} in guild {guild_id} is gone or cannot be posted to.");
    }
    let can_ban = bot.allowed(guild_id, &guild, Permissions::BAN_MEMBERS);
    let mut embed = ban_embed(ban, "Новий бан на іншому сервері");

    let mut auto_banned = false;
    if can_ban && db::is_trusted_moderator(&bot.db, guild_id, ban.actor.id).await? {
        match apply_ban(bot, guild_id, ban.target.id, ban.reason.as_deref()).await {
            Ok(()) => auto_banned = true,
            // Left to the manual flow when the ban itself is refused.
            Err(error) => errors::log(&error),
        }
    }

    // Once the ban went through, a failure to post must not lead to the manual
    // flow, which would offer live buttons for a user already banned here.
    if auto_banned {
        embed.description = Some(format!(
            "**Статус:** застосовано автоматично, довірений модератор {} ({})",
            display_name(&ban.actor),
            ban.actor.id
        ));
        post_notice(bot, channel_id, &embed, &ban_buttons(true)).await?;
        return Ok(());
    }

    let (footer, buttons) = if can_ban {
        (
            "Якщо кнопки з якоїсь причини не працюють, скористайтеся командою нижче.",
            ban_buttons(false),
        )
    } else {
        // Buttons the bot could not act on would only ever fail.
        (
            "У бота відсутні права на бан. Для створення такого самого бану на цьому сервері вам доведеться скопіювати та відправити текстову команду нижче.",
            Vec::new(),
        )
    };
    embed.footer = Some(footer_text(footer));
    let notice = post_notice(bot, channel_id, &embed, &buttons).await?;
    post_command(bot, notice, ban).await;
    Ok(())
}

pub fn footer_text(text: &str) -> EmbedFooter {
    EmbedFooter {
        icon_url: None,
        proxy_icon_url: None,
        text: text.to_owned(),
    }
}

/// How many of the participating servers a ban reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach {
    pub delivered: usize,
    pub total: usize,
}

/// Sends the ban to every participating server except the one it came from.
/// Fails only when it could not start; servers that fail are counted out.
pub async fn fan_out(bot: &Bot, ban: &Ban) -> Result<Reach> {
    let destinations = db::list_bans_sharing_channels(&bot.db, ban.guild_id).await?;
    let mut delivered = 0;
    for destination in &destinations {
        match notify_guild(bot, ban, *destination).await {
            Ok(()) => delivered += 1,
            Err(error) => errors::log(&error),
        }
    }
    Ok(Reach {
        delivered,
        total: destinations.len(),
    })
}
