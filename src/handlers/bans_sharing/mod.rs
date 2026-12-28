//! Bans sharing across servers.
//!
//! The bot watches each server's audit log and offers to pass new bans on (see
//! `confirm`). `/bans_sharing share` and the "Поширити бан" context menu do the
//! same thing on demand, for bans that happened while the bot was away.
//!
//! On the receiving side moderators get "ban too" and "ignore" buttons, or the
//! ban is applied automatically when it came from a trusted moderator.

pub mod confirm;
pub mod share;

use anyhow::{Result, bail};
use twilight_model::channel::message::embed::Embed;
use twilight_model::guild::Permissions;
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, UserMarker},
};
use twilight_model::user::User;

use crate::db;
use crate::discord::{
    Problem, call, channel_mention, color, display_name, embed, empty_embed, error_embed,
    is_api_code, parse_snowflake, problem_fields, refused, success_embed, user_facing_message,
    user_mention, with_description,
};
use crate::errors;
use crate::interaction::{Interaction, Payload, ephemeral_error};
use share::{
    Ban, Reach, TARGET_ID_FIELD, apply_ban, ban_buttons, ban_embed, embed_reason, embed_user,
    fan_out, post_notice,
};

pub async fn bans_sharing(interaction: &Interaction) -> Result<()> {
    match interaction.subcommand() {
        "share" => {
            share_on_demand(
                interaction,
                interaction.required_user("user")?,
                interaction.string_option("reason"),
            )
            .await
        }
        "set_channel" => set_channel(interaction).await,
        "check_config" => check_config(interaction).await,
        "add_trusted_moderator" => add_trusted_moderator(interaction).await,
        "remove_trusted_moderator" => remove_trusted_moderator(interaction).await,
        _ => {
            interaction
                .reply(ephemeral_error("Помилка", "Невідома команда."))
                .await
        }
    }
}

pub async fn share_ban_user(interaction: &Interaction) -> Result<()> {
    share_on_demand(interaction, interaction.target_user()?, None).await
}

/// One record per banned user is kept network-wide, and it is written when the
/// ban is first noticed - not when it is actually passed on. So "handled" is the
/// honest word here: the ban may have been shared, declined, or left to expire.
const ALREADY_HANDLED: &str = "Бан вже опрацьовано";

fn handled_text(target: Id<UserMarker>) -> String {
    format!(
        "Бан користувача {} вже опрацьовано раніше.",
        user_mention(target)
    )
}

/// Discord's error code for a user who is not banned.
const UNKNOWN_BAN: u64 = 10026;

/// Shares a ban on demand. Unlike the audit log path this cannot assume the ban
/// is real, so it checks with Discord first: servers that trust the moderator
/// apply it automatically.
async fn share_on_demand(
    interaction: &Interaction,
    target: &User,
    reason: Option<&str>,
) -> Result<()> {
    if !interaction.allowed(Permissions::BAN_MEMBERS) {
        return interaction.refuse().await;
    }
    let ctx = &interaction.ctx;
    let guild_id = interaction.guild_id;

    let settings = db::get_guild(&ctx.db, guild_id).await?;
    let Some(channel) = settings.bans_sharing_channel_id else {
        return interaction
            .reply(ephemeral_error(
                "Не налаштовано канал сповіщень.",
                "Налаштуйте канал сповіщень за допомогою команди `/bans_sharing set_channel`.",
            ))
            .await;
    };
    // A cheap upfront answer for the common case. The claim below is what
    // actually prevents a double share.
    if db::has_seen_ban(&ctx.db, target.id).await? {
        return interaction
            .reply(ephemeral_error(ALREADY_HANDLED, handled_text(target.id)))
            .await;
    }

    interaction.defer_reply().await?;

    if let Err(error) = call(|| ctx.discord.ban(guild_id, target.id)).await {
        if is_api_code(&error, UNKNOWN_BAN) {
            return interaction
                .edit_reply(error_embed(
                    "Користувача не забанено",
                    format!(
                        "{} не забанений на цьому сервері. Спочатку забаньте його, потім поширюйте бан.",
                        user_mention(target.id)
                    ),
                ))
                .await;
        }
        return Err(error);
    }

    // Claimed before the fan-out, so two moderators sharing the same ban at the
    // same moment cannot both notify every server.
    if !db::claim_ban(&ctx.db, target.id, interaction.user.id, reason).await? {
        return interaction
            .edit_reply(error_embed(ALREADY_HANDLED, handled_text(target.id)))
            .await;
    }

    let ban = Ban {
        guild_id,
        guild_name: interaction.guild_name.clone(),
        actor: interaction.user.clone(),
        target: target.clone(),
        reason: reason.map(str::to_owned),
    };
    let Reach { delivered, total } = match fan_out(ctx, &ban).await {
        Ok(reach) => reach,
        Err(error) => {
            // Servers that fail are counted out, so this is something unexpected.
            // Release the claim rather than marking the ban seen for good.
            db::release_ban(&ctx.db, target.id).await?;
            return Err(error);
        }
    };

    // Local notice, so the originating server keeps a record too. The fan-out
    // already happened, so failing to post it is only logged.
    if ctx.is_sendable(guild_id, channel).await? {
        let local = with_description(
            &ban_embed(&ban, "Новий бан на цьому сервері"),
            format!(
                "**Статус:** поширено на {delivered} з {total} серверів модератором {}",
                user_mention(interaction.user.id)
            ),
        );
        if let Err(error) = post_notice(ctx, channel, &local, &[]).await {
            errors::log(&error);
        }
    }

    interaction
        .edit_reply(success_embed(
            "Бан поширено",
            format!(
                "Сповіщення про бан {} відправлено на {delivered} з {total} серверів.",
                user_mention(target.id)
            ),
        ))
        .await
}

async fn set_channel(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::ADMINISTRATOR) {
        return interaction.refuse().await;
    }
    let ctx = &interaction.ctx;
    let channel = interaction.required_channel("channel")?;
    interaction.defer_reply().await?;

    let no_access = || {
        error_embed(
            "Відсутній доступ",
            format!(
                "Відсутній доступ до каналу сповіщень {}, перевірте налаштування ролей.",
                channel_mention(channel)
            ),
        )
    };
    if !ctx.is_sendable(interaction.guild_id, channel).await? {
        return interaction.edit_reply(no_access()).await;
    }
    // The test message is what actually proves the bot can post there.
    let test = [embed(
        "Перевірка",
        format!(
            "Тестове повідомлення для перевірки доступу до каналу сповіщень {}.",
            channel_mention(channel)
        ),
    )];
    if let Err(error) = call(|| ctx.discord.create_message(channel).embeds(&test)).await {
        if refused(&error).is_some() {
            return interaction.edit_reply(no_access()).await;
        }
        return Err(error);
    }

    db::set_bans_sharing_channel(&ctx.db, interaction.guild_id, channel).await?;
    interaction
        .edit_reply(success_embed(
            "Змінено канал сповіщень бота",
            format!("Новий канал сповіщень: {}", channel_mention(channel)),
        ))
        .await
}

async fn check_config(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::ADMINISTRATOR) {
        return interaction.refuse().await;
    }
    interaction.defer_reply().await?;

    let ctx = &interaction.ctx;
    let guild_id = interaction.guild_id;
    let mut problems: Vec<Problem> = Vec::new();

    // Without this the gateway never delivers ban events, so sharing would only
    // ever work through the manual command.
    if !ctx.allowed(guild_id, &ctx.guild(guild_id)?, Permissions::VIEW_AUDIT_LOG) {
        problems.push((
            "Відсутній дозвіл на перегляд Audit Log.".to_owned(),
            "Надайте боту доступ до Audit Log.".to_owned(),
        ));
    }

    let settings = db::get_guild(&ctx.db, guild_id).await?;
    if let Some(channel) = settings.bans_sharing_channel_id {
        if let Err(error) = send_test_messages(interaction, channel).await {
            problems.push((
                format!(
                    "Не вдалося відправити повідомлення в канал {}.",
                    channel_mention(channel)
                ),
                user_facing_message(&error),
            ));
        }
    } else {
        problems.push((
            "Не налаштовано канал сповіщень.".to_owned(),
            "Налаштуйте канал сповіщень за допомогою команди `/bans_sharing set_channel`"
                .to_owned(),
        ));
    }

    let trusted: Vec<String> = db::list_trusted_moderators(&ctx.db, guild_id)
        .await?
        .into_iter()
        .map(|moderator| format!("{} ({})", moderator.user_global_name, moderator.user_id))
        .collect();
    let (description, color) = if problems.is_empty() {
        let trusted = if trusted.is_empty() {
            "немає".to_owned()
        } else {
            trusted.join(", ")
        };
        (
            format!("Все ок.\nДовірені модератори: {trusted}"),
            color::GREEN,
        )
    } else {
        (
            "Помилка. Необхідні наступні права для каналу сповіщень:\n* View Channel\n* Send Messages\n* Read Messages History\n* Embed Links".to_owned(),
            color::RED,
        )
    };
    interaction
        .edit_reply(Embed {
            color: Some(color),
            fields: problem_fields(problems),
            ..embed(
                "Результати перевірки налаштувань шарингу банів",
                description,
            )
        })
        .await
}

/// An embed and a reply to it: everything a ban notice needs to be able to do.
async fn send_test_messages(interaction: &Interaction, channel: Id<ChannelMarker>) -> Result<()> {
    let ctx = &interaction.ctx;
    if !ctx.is_sendable(interaction.guild_id, channel).await? {
        bail!("Channel is gone or is not a text channel.");
    }
    let test = [embed("Перевірка", "Тестове повідомлення-вставка (embed).")];
    let posted = call(|| ctx.discord.create_message(channel).embeds(&test))
        .await?
        .model()
        .await?;
    call(|| {
        ctx.discord
            .create_message(channel)
            .reply(posted.id)
            .content("Тестове текстове повідомлення.")
    })
    .await?;
    Ok(())
}

async fn add_trusted_moderator(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::BAN_MEMBERS) {
        return interaction.refuse().await;
    }
    let ctx = &interaction.ctx;
    let given = interaction.required_string("user_id")?;
    let user = match parse_snowflake(given) {
        Some(id) => ctx.user(id).await.ok(),
        None => None,
    };
    let Some(user) = user else {
        return interaction
            .reply(error_embed(
                "Користувача не знайдено",
                format!("Користувач з ідентифікатором {given}, не знайдений."),
            ))
            .await;
    };

    let name = display_name(&user);
    let added = db::add_trusted_moderator(
        &ctx.db,
        interaction.guild_id,
        user.id,
        name,
        interaction.user.id,
    )
    .await?;
    let answer = if added {
        success_embed(
            "Успішно",
            format!(
                "Додано довіреного модератора: {name}. За умови наявності відповідних дозволів у бота, бани цього модератора на інших серверах будуть автоматично застосовані і тут."
            ),
        )
    } else {
        error_embed(
            "Помилка",
            format!("Користувач {name} вже є довіреним модератором на цьому сервері."),
        )
    };
    interaction.reply(answer).await
}

async fn remove_trusted_moderator(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::BAN_MEMBERS) {
        return interaction.refuse().await;
    }
    let given = interaction.required_string("user_id")?;
    let removed = match parse_snowflake(given) {
        Some(id) => {
            db::remove_trusted_moderator(&interaction.ctx.db, interaction.guild_id, id).await?
        }
        None => None,
    };
    let answer = match removed {
        Some(name) => success_embed(
            "Успішно",
            format!("Видалено модератора з довірених: {name}."),
        ),
        None => error_embed(
            "Користувача не знайдено",
            format!("Користувач з ідентифікатором {given} не є довіреним модератором."),
        ),
    };
    interaction.reply(answer).await
}

// Buttons on ban notices in receiving servers.

/// Disabled buttons are how a notice records that its decision is final, so a
/// click carrying one arrived against components a client still had cached.
/// Acting on it would rewrite a settled status - "проігноровано" over a user who
/// is actually banned.
///
/// Note this deliberately does not look at the description: a failed ban attempt
/// sets one and leaves the buttons live precisely so the moderator can retry.
fn settled() -> Payload {
    ephemeral_error("Помилка", "Це сповіщення вже опрацьовано.")
}

pub async fn ban_button(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::BAN_MEMBERS) {
        return interaction.refuse().await;
    }
    if interaction.button_disabled() {
        return interaction.reply(settled()).await;
    }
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

    // The ban is applied in the guild the button was clicked in, never the one
    // named in the embed: the embed is editable in principle, the interaction's
    // guild is signed by Discord.
    interaction.defer_update().await?;
    let banned = apply_ban(
        &interaction.ctx,
        interaction.guild_id,
        target,
        embed_reason(embed),
    )
    .await;
    let (status, settled) = match banned {
        Ok(()) => (
            format!(
                "теж забанено модератором {}.",
                user_mention(interaction.user.id)
            ),
            true,
        ),
        Err(error) => match refused(&error) {
            Some(status) => (
                format!(
                    "не вдалося забанити (Discord відповів {status}). Перевірте права бота або скористайтеся текстовою командою нижче."
                ),
                false,
            ),
            None => return Err(error),
        },
    };
    interaction
        .edit_reply(
            Payload::from(with_description(embed, format!("**Статус:** {status}")))
                .with_components(ban_buttons(settled)),
        )
        .await
}

pub async fn skip_button(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::BAN_MEMBERS) {
        return interaction.refuse().await;
    }
    if interaction.button_disabled() {
        return interaction.reply(settled()).await;
    }
    let embed = interaction
        .message_embed()
        .cloned()
        .unwrap_or_else(empty_embed);
    let status = format!(
        "**Статус:** проігноровано модератором {}",
        user_mention(interaction.user.id)
    );
    interaction
        .update(Payload::from(with_description(&embed, status)).with_components(ban_buttons(true)))
        .await
}
