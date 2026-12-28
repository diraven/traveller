use anyhow::Result;
use twilight_http::request::AuditLogReason;
use twilight_model::channel::message::Embed;
use twilight_model::guild::Permissions;

use crate::db;
use crate::discord::{
    Problem, call, color, embed, error_embed, problem_fields, refused, role_mention, success_embed,
    user_mention,
};
use crate::errors;
use crate::interaction::{Interaction, ephemeral_error};

pub async fn verification(interaction: &Interaction) -> Result<()> {
    match interaction.subcommand() {
        "set_role" => set_role(interaction).await,
        "check_config" => check_config(interaction).await,
        _ => {
            interaction
                .reply(ephemeral_error("Помилка", "Невідома команда."))
                .await
        }
    }
}

async fn set_role(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::ADMINISTRATOR) {
        return interaction.refuse().await;
    }
    let role = interaction.required_role("role")?;
    db::set_verification_role(&interaction.ctx.db, interaction.guild_id, role).await?;
    interaction
        .reply(success_embed(
            "Змінено роль верифікації",
            format!("Нова роль верифікації: {}", role_mention(role)),
        ))
        .await
}

async fn check_config(interaction: &Interaction) -> Result<()> {
    if !interaction.allowed(Permissions::ADMINISTRATOR) {
        return interaction.refuse().await;
    }
    interaction.defer_reply().await?;

    let ctx = &interaction.ctx;
    let guild = ctx.guild(interaction.guild_id)?;
    let mut problems: Vec<Problem> = Vec::new();

    // Guild-wide, not the channel's effective permissions: Manage Roles is
    // channel-overridable, and what matters is whether the bot holds it at all.
    if !ctx.allowed(interaction.guild_id, &guild, Permissions::MANAGE_ROLES) {
        problems.push((
            "Відсутній дозвіл на управління ролями.".to_owned(),
            "Надайте боту доступ до управління ролями.".to_owned(),
        ));
    }

    let settings = db::get_guild(&ctx.db, interaction.guild_id).await?;
    match settings.verification_role_id {
        None => problems.push((
            "Роль верифікації не задана.".to_owned(),
            "Вкажіть роль верифікації для бота за допомогою команди `/verification set_role`."
                .to_owned(),
        )),
        Some(role) if !guild.has_role(role) => problems.push((
            "Роль верифікації не знайдено.".to_owned(),
            "Роль видалено. Вкажіть нову за допомогою `/verification set_role`.".to_owned(),
        )),
        Some(role) if !guild.can_grant(role) => problems.push((
            format!("Відсутній дозвіл для видачі ролі {}.", role_mention(role)),
            "Перевірте щоб роль була розташована нижче ролі бота.".to_owned(),
        )),
        Some(_) => {}
    }

    let (description, color) = if problems.is_empty() {
        ("Все ок.", color::GREEN)
    } else {
        ("", color::RED)
    };
    interaction
        .edit_reply(Embed {
            color: Some(color),
            fields: problem_fields(problems),
            ..embed("Результати перевірки налаштувань верифікації", description)
        })
        .await
}

pub async fn verify(interaction: &Interaction) -> Result<()> {
    let ctx = &interaction.ctx;
    let actor = &interaction.user;
    let target = interaction.required_user("member")?;

    if target.id == actor.id {
        return interaction
            .reply(error_embed(
                "???",
                "Самоверифікацією... кхм-кхм... краще займатися деінде.",
            ))
            .await;
    }
    if target.id == ctx.me {
        return interaction
            .reply(error_embed("???", "А мене за шо?)"))
            .await;
    }

    let config_error = || {
        error_embed(
            "Помилка",
            "Скористайтесь командою `/verification check_config` (тільки для адміністраторів) для налаштування верифікації.",
        )
    };
    let settings = db::get_guild(&ctx.db, interaction.guild_id).await?;
    let Some(role) = settings.verification_role_id else {
        return interaction.reply(config_error()).await;
    };
    if !interaction.roles.contains(&role) {
        return interaction
            .reply(error_embed(
                "Помилка",
                "Тільки верифіковані користувачі можуть верифікувати інших.",
            ))
            .await;
    }
    let Some(member) = interaction.resolved_member(target.id) else {
        return interaction
            .reply(error_embed(
                "Помилка",
                "Користувача не знайдено на цьому сервері.",
            ))
            .await;
    };
    if member.roles.contains(&role) {
        return interaction
            .reply(error_embed(
                "Помилка",
                format!("Користувача {} вже верифіковано.", user_mention(target.id)),
            ))
            .await;
    }

    // Granting a role can hit a rate limit, which would blow the three-second
    // deadline, so everything past the cheap guards runs deferred.
    interaction.defer_reply().await?;
    let reason = format!("{} '{}' ({})", user_mention(actor.id), actor.name, actor.id);
    let granted = call(|| {
        ctx.discord
            .add_guild_member_role(interaction.guild_id, target.id, role)
            .reason(&reason)
    })
    .await;
    if let Err(error) = granted {
        if refused(&error).is_some() {
            errors::log(&error);
            return interaction.edit_reply(config_error()).await;
        }
        return Err(error);
    }

    interaction
        .edit_reply(success_embed(
            "Верифікація",
            format!(
                "{} верифікує {} відкриваючи доступ до голосових каналів, постингу посилань, картинок та ін.",
                user_mention(actor.id),
                user_mention(target.id)
            ),
        ))
        .await
}
