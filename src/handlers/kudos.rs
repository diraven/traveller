//! `/kudos` and the "Вручити досягнення" user menu entry open a form for an
//! achievement badge for a member; sending it posts the badge as the site's card
//! with a button opening it on the kudos site. `/kudos_show` does the same for
//! an existing badge link. Badges made here are unsigned, so the form offers
//! every rarity but unique, which only exists signed; a signed one shows fine.

use anyhow::{Context as _, Result};
use chrono::{DateTime, Utc};
use chrono_tz::Europe::Kyiv;
use serde_json::json;
use twilight_model::channel::message::component::{
    ButtonStyle, Component, Label, SelectMenu, SelectMenuOption, SelectMenuType, TextDisplay,
    TextInput, TextInputStyle,
};
use twilight_model::channel::message::{AllowedMentions, component::Button};
use twilight_model::http::attachment::Attachment;
use twilight_model::http::interaction::InteractionResponseData;
use twilight_model::user::User;

use crate::discord::{action_row, button, display_name, user_mention};
use crate::interaction::{Interaction, Payload, ephemeral_error};
use crate::kudos::{
    BadgeError, KEYS, KUDOS_URL, MAX_DESCRIPTION, MAX_TITLE, Opened, Tier, encode, open,
};

fn tier_label(tier: Tier) -> &'static str {
    match tier {
        Tier::Common => "Звичайне досягнення",
        Tier::Uncommon => "Незвичайне досягнення",
        Tier::Rare => "Рідкісне досягнення",
        Tier::Epic => "Епічне досягнення",
        Tier::Legendary => "Легендарне досягнення",
        Tier::Unique => "Унікальне досягнення",
    }
}

fn error_text(error: BadgeError) -> &'static str {
    match error {
        BadgeError::BrokenLink => "Посилання пошкоджене.",
        BadgeError::TooBig => "Значок завеликий.",
        BadgeError::NoTitle => "Значку потрібна назва.",
        BadgeError::TooLong => "Текст задовгий.",
        BadgeError::BadIcon => "Іконка - це один емодзі або до двох літер.",
        BadgeError::BadTier => "Невідома рідкість.",
        BadgeError::BadDate => "Дата має виглядати як 2026, 2026-12 або 2026-12-13.",
        BadgeError::NewerVersion => "Значок зроблено новішою версією kudos.",
        BadgeError::Unsigned => "Цей значок не підписаний, тож він не справжній.",
        BadgeError::UnknownKey => "Значок підписано невідомим ключем.",
        BadgeError::BadSignature => "Підпис значка не збігається.",
    }
}

/// A moment's date in Kyiv, as YYYY-MM-DD.
pub fn kyiv_date(moment: DateTime<Utc>) -> String {
    moment.with_timezone(&Kyiv).format("%Y-%m-%d").to_string()
}

async fn draw(interaction: &Interaction, opened: &Opened) -> Result<Vec<u8>> {
    let signed = opened.issuer.is_some();
    interaction.ctx.cards.draw(&opened.badge, signed).await
}

/// The badge as the site draws it, with a button opening the full card: Discord
/// opens images in its own viewer, so the picture itself can't link anywhere.
fn badge_message(link: &str, card: Vec<u8>) -> Payload {
    Payload {
        attachments: vec![Attachment::from_bytes("card.png".to_owned(), card, 0)],
        components: Some(action_row([Button {
            url: Some(link.to_owned()),
            ..button(ButtonStyle::Link, "Відкрити на kudos")
        }])),
        ..Payload::default()
    }
}

async fn refuse_badge(interaction: &Interaction, error: BadgeError) -> Result<()> {
    interaction
        .reply(ephemeral_error("Помилка", error_text(error)))
        .await
}

/// The form's custom id: the prefix, then the member the badge is for.
pub const FORM_PREFIX: &str = "kudos:give:";

const TITLE: &str = "title";
const DESCRIPTION: &str = "description";
const ICON: &str = "icon";
const RARITY: &str = "rarity";

/// A badge sent without an icon gets the site's default.
const DEFAULT_ICON: &str = "🏆";

/// Discord caps a form's title at 45 characters.
fn form_title(name: &str) -> String {
    let title = format!("Досягнення для {name}");
    if title.encode_utf16().count() <= 45 {
        return title;
    }
    let mut units = 0;
    let mut short: String = title
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= 44
        })
        .collect();
    short.push('…');
    short
}

fn label(label: &str, description: Option<&str>, component: Component) -> Component {
    Component::Label(Label {
        component: Box::new(component),
        description: description.map(str::to_owned),
        id: None,
        label: label.to_owned(),
    })
}

fn text_input(custom_id: &str, max_length: usize) -> TextInput {
    #[allow(deprecated)]
    TextInput {
        custom_id: custom_id.to_owned(),
        id: None,
        label: None,
        max_length: u16::try_from(max_length).ok(),
        min_length: None,
        placeholder: None,
        required: Some(false),
        style: TextInputStyle::Short,
        value: None,
    }
}

/// The form for a badge for `member`: five parts, Discord's most, rarity first.
/// The icon is pasted in, with a link below it to copy one from, as a form's
/// text field has no emoji picker. The date is always the day it's given, so it
/// isn't asked.
pub fn form(member: &User) -> InteractionResponseData {
    let rarity = SelectMenu {
        channel_types: None,
        custom_id: RARITY.to_owned(),
        default_values: None,
        disabled: false,
        id: None,
        kind: SelectMenuType::Text,
        max_values: None,
        min_values: None,
        options: Some(
            Tier::ALL
                .into_iter()
                .filter(|tier| *tier != Tier::Unique)
                .map(|tier| SelectMenuOption {
                    default: tier == Tier::default(),
                    description: None,
                    emoji: None,
                    label: tier_label(tier).to_owned(),
                    value: tier.id().to_owned(),
                })
                .collect(),
        ),
        placeholder: None,
        required: None,
    };
    let icon = TextInput {
        value: Some(DEFAULT_ICON.to_owned()),
        ..text_input(ICON, 24)
    };
    let title = TextInput {
        required: Some(true),
        ..text_input(TITLE, MAX_TITLE)
    };
    let description = TextInput {
        style: TextInputStyle::Paragraph,
        placeholder: Some("Що зроблено, у рядок-два.".to_owned()),
        ..text_input(DESCRIPTION, MAX_DESCRIPTION)
    };
    InteractionResponseData {
        custom_id: Some(format!("{FORM_PREFIX}{}", member.id)),
        title: Some(form_title(display_name(member))),
        components: Some(vec![
            label("Рідкість", None, Component::SelectMenu(rarity)),
            label(
                "Іконка",
                Some("Один емодзі або до двох літер."),
                Component::TextInput(icon),
            ),
            Component::TextDisplay(TextDisplay {
                content: format!("[обрати емоджі]({KUDOS_URL}emoji/?lang=uk)"),
                id: None,
            }),
            label("Назва", None, Component::TextInput(title)),
            label("Опис", None, Component::TextInput(description)),
        ]),
        ..InteractionResponseData::default()
    }
}

/// `/kudos`: the form for the picked member.
pub async fn give(interaction: &Interaction) -> Result<()> {
    interaction
        .show_form(form(interaction.required_user("member")?))
        .await
}

/// "Вручити досягнення" in a member's Apps menu: the form for them.
pub async fn give_user(interaction: &Interaction) -> Result<()> {
    interaction
        .show_form(form(interaction.target_user()?))
        .await
}

/// The sent form: a badge from whoever sent it to the member it was for.
pub async fn submit(interaction: &Interaction) -> Result<()> {
    let member = interaction
        .form()
        .and_then(|form| form.custom_id.strip_prefix(FORM_PREFIX))
        .and_then(|id| id.parse().ok())
        .context("The form names no member.")?;
    let member = interaction.ctx.user(member).await?;

    let field = |id| {
        interaction
            .form_value(id)
            .map(str::trim)
            .filter(|value| !value.is_empty())
    };
    let link = encode(&json!({
        "t": field(TITLE).unwrap_or_default(),
        "d": field(DESCRIPTION).unwrap_or_default(),
        "i": field(ICON).unwrap_or(DEFAULT_ICON),
        "r": field(RARITY).unwrap_or_default(),
        "to": member.name,
        "by": interaction.user.name,
        "on": kyiv_date(Utc::now()),
    }))
    .and_then(|link| open(&link, &KEYS).map(|opened| (link, opened)));
    let (link, opened) = match link {
        Ok(made) => made,
        Err(error) => return refuse_badge(interaction, error).await,
    };

    // Deferred first: on a busy server drawing could outlast Discord's three
    // seconds to answer.
    interaction.defer_reply().await?;
    let card = draw(interaction, &opened).await?;
    interaction
        .edit_reply(Payload {
            content: Some(format!(
                "{} вручає досягнення {}!",
                user_mention(interaction.user.id),
                user_mention(member.id)
            )),
            allowed_mentions: Some(AllowedMentions {
                users: vec![member.id],
                ..AllowedMentions::default()
            }),
            ..badge_message(&link, card)
        })
        .await
}

/// `/kudos_show`: the badge behind a link, signature checked.
pub async fn show(interaction: &Interaction) -> Result<()> {
    let opened = match open(interaction.required_string("link")?, &KEYS) {
        Ok(opened) => opened,
        Err(error) => return refuse_badge(interaction, error).await,
    };
    // Rebuilt on the site's address, so the button never links elsewhere.
    let link = format!("{KUDOS_URL}#{}", opened.fragment);
    interaction.defer_reply().await?;
    let card = draw(interaction, &opened).await?;
    interaction.edit_reply(badge_message(&link, card)).await
}
