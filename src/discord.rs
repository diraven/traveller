//! Small helpers shared by the handlers: the embed vocabulary the bot has always
//! used, and calls to Discord's REST API.

use std::fmt::Write;
use std::future::IntoFuture;

use anyhow::Result;
use twilight_http::error::ErrorType;
use twilight_http::{Error, Response};
use twilight_model::channel::message::component::{ActionRow, Button, ButtonStyle, Component};
use twilight_model::channel::message::embed::{Embed, EmbedField};
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, RoleMarker, UserMarker},
};
use twilight_model::user::User;

/// Embed colors matching discord.py's `discord.Color` presets.
pub mod color {
    pub const RED: u32 = 0xe7_4c3c;
    pub const GREEN: u32 = 0x2e_cc71;
    pub const BLUE: u32 = 0x34_98db;
}

pub fn embed(title: impl Into<String>, description: impl Into<String>) -> Embed {
    Embed {
        title: Some(title.into()),
        description: Some(description.into()),
        ..empty_embed()
    }
}

pub fn empty_embed() -> Embed {
    Embed {
        author: None,
        color: None,
        description: None,
        fields: Vec::new(),
        flags: None,
        footer: None,
        image: None,
        kind: "rich".to_owned(),
        provider: None,
        thumbnail: None,
        timestamp: None,
        title: None,
        url: None,
        video: None,
    }
}

pub fn error_embed(title: impl Into<String>, description: impl Into<String>) -> Embed {
    Embed {
        color: Some(color::RED),
        ..embed(title, description)
    }
}

pub fn success_embed(title: impl Into<String>, description: impl Into<String>) -> Embed {
    Embed {
        color: Some(color::GREEN),
        ..embed(title, description)
    }
}

/// The same embed with its status line replaced.
pub fn with_description(embed: &Embed, description: impl Into<String>) -> Embed {
    Embed {
        description: Some(description.into()),
        ..embed.clone()
    }
}

/// A problem a configuration check found, and what to do about it.
pub type Problem = (String, String);

pub fn problem_fields(problems: Vec<Problem>) -> Vec<EmbedField> {
    problems
        .into_iter()
        .map(|(name, value)| EmbedField {
            inline: false,
            name,
            value,
        })
        .collect()
}

pub fn button(style: ButtonStyle, label: &str) -> Button {
    Button {
        custom_id: None,
        disabled: false,
        emoji: None,
        id: None,
        label: Some(label.to_owned()),
        sku_id: None,
        style,
        url: None,
    }
}

pub fn action_row(buttons: impl IntoIterator<Item = Button>) -> Vec<Component> {
    vec![Component::ActionRow(ActionRow {
        id: None,
        components: buttons.into_iter().map(Component::Button).collect(),
    })]
}

pub fn user_mention(id: Id<UserMarker>) -> String {
    format!("<@{id}>")
}

pub fn role_mention(id: Id<RoleMarker>) -> String {
    format!("<@&{id}>")
}

pub fn channel_mention(id: Id<ChannelMarker>) -> String {
    format!("<#{id}>")
}

pub fn display_name(user: &User) -> &str {
    user.global_name.as_deref().unwrap_or(&user.name)
}

pub fn avatar_url(user: &User) -> Option<String> {
    let hash = user.avatar?;
    let mut url = format!("https://cdn.discordapp.com/avatars/{}/{hash}", user.id);
    let extension = if hash.is_animated() { "gif" } else { "webp" };
    write!(url, ".{extension}").expect("writing to memory");
    Some(url)
}

/// Discord snowflakes are numeric. Commands that take one as text have to check
/// before it reaches a bigint column, and the column is signed, so a longer
/// number is out of range rather than merely unknown.
pub fn parse_snowflake<T>(text: &str) -> Option<Id<T>> {
    if !(17..=19).contains(&text.len()) || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let id: i64 = text.parse().ok()?;
    Id::new_checked(id.cast_unsigned())
}

/// How often a call is repeated when Discord fails to answer it.
const RETRIES: u32 = 3;

/// Runs a REST request, repeating it when Discord has a hiccup. The library
/// handles rate limits but leaves server errors and timeouts to us.
pub async fn call<T, F, R>(request: F) -> Result<Response<T>>
where
    F: Fn() -> R,
    R: IntoFuture<Output = Result<Response<T>, Error>>,
{
    let mut retries = 0;
    loop {
        match request().await {
            Err(error) if retries < RETRIES && is_hiccup(&error) => retries += 1,
            result => return Ok(result?),
        }
    }
}

fn is_hiccup(error: &Error) -> bool {
    match error.kind() {
        ErrorType::Response { status, .. } => status.is_server_error(),
        // A gateway's own error page is not the JSON an error normally is.
        ErrorType::Parsing { .. } | ErrorType::RequestTimedOut | ErrorType::RequestError => true,
        _ => false,
    }
}

/// The status Discord refused a request with, unless the error is something else.
fn response_status(error: &anyhow::Error) -> Option<u16> {
    match error.downcast_ref::<Error>()?.kind() {
        ErrorType::Response { status, .. } => Some(status.get()),
        ErrorType::Unauthorized => Some(401),
        _ => None,
    }
}

/// Whether Discord understood the request and refused it, and with what status.
pub fn refused(error: &anyhow::Error) -> Option<u16> {
    response_status(error).filter(|status| *status < 500)
}

/// Whether the error is Discord's own error `code`.
pub fn is_api_code(error: &anyhow::Error, code: u64) -> bool {
    use twilight_http::api_error::ApiError;
    match error.downcast_ref::<Error>().map(Error::kind) {
        Some(ErrorType::Response {
            error: ApiError::General(api),
            ..
        }) => api.code == code,
        _ => false,
    }
}

/// Keeps internal detail such as request paths out of public channels.
pub fn user_facing_message(error: &anyhow::Error) -> String {
    match response_status(error) {
        Some(status) => format!("Discord відповів помилкою {status}."),
        None => "Спробуйте ще раз пізніше.".to_owned(),
    }
}
