use anyhow::Result;
use serde::Deserialize;
use serde_json::{Map, Number, Value};
use twilight_model::channel::message::embed::{Embed, EmbedField, EmbedFooter, EmbedThumbnail};

use crate::discord::{empty_embed, error_embed};
use crate::interaction::Interaction;

pub const RUSSIAN_WARSHIP_API: &str = "https://russianwarship.rip/api/v2";

const THUMBNAIL_URL: &str = "https://upload.wikimedia.org/wikipedia/commons/thumb/5/55/Emblem_of_the_Ukrainian_Armed_Forces.svg/1024px-Emblem_of_the_Ukrainian_Armed_Forces.svg.png";

#[derive(Deserialize)]
struct Response {
    message: Option<String>,
    errors: Option<Value>,
    data: Option<Statistics>,
}

#[derive(Deserialize)]
struct Statistics {
    date: String,
    day: Number,
    resource: String,
    // Maps keep the order the site lists the losses in.
    stats: Map<String, Value>,
    increase: Map<String, Value>,
}

pub async fn fetch_losses(web: &reqwest::Client, api: &str) -> Result<Embed> {
    let response: Response = web
        .get(format!("{api}/statistics/latest"))
        .send()
        .await?
        .json()
        .await?;

    let (None, Some(data)) = (response.errors, response.data) else {
        return Ok(error_embed(
            "Втрати ворога: помилка",
            response
                .message
                .unwrap_or_else(|| "Невідома помилка.".to_owned()),
        ));
    };
    Ok(Embed {
        title: Some("Втрати ворога".to_owned()),
        url: Some(data.resource),
        fields: data
            .stats
            .iter()
            .map(|(name, value)| {
                let increase = data
                    .increase
                    .get(name)
                    .filter(|increase| !increase.is_null())
                    .map_or_else(|| "0".to_owned(), Value::to_string);
                EmbedField {
                    inline: true,
                    name: name.clone(),
                    value: format!("{value} (+{increase})"),
                }
            })
            .collect(),
        footer: Some(EmbedFooter {
            icon_url: None,
            proxy_icon_url: None,
            text: format!("Станом на {}, {}й день війни", data.date, data.day),
        }),
        thumbnail: Some(EmbedThumbnail {
            height: None,
            proxy_url: None,
            url: THUMBNAIL_URL.to_owned(),
            width: None,
        }),
        ..empty_embed()
    })
}

pub async fn rusni_pyzda(interaction: &Interaction) -> Result<()> {
    // The upstream API is slow often enough to blow the three-second deadline.
    interaction.defer_reply().await?;
    let losses = fetch_losses(&interaction.ctx.web, RUSSIAN_WARSHIP_API).await?;
    interaction.edit_reply(losses).await
}
