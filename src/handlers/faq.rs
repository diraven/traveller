use anyhow::Result;
use twilight_model::channel::message::embed::{Embed, EmbedImage};

use crate::discord::embed;
use crate::faq_entries::FAQ_ENTRIES;
use crate::interaction::{Interaction, ephemeral_error};

pub async fn faq(interaction: &Interaction) -> Result<()> {
    let name = interaction.subcommand();
    let Some(entry) = FAQ_ENTRIES.iter().find(|entry| entry.name == name) else {
        return interaction
            .reply(ephemeral_error(
                "Помилка",
                format!("Невідомий розділ ЧаПів: {name}."),
            ))
            .await;
    };
    interaction
        .reply(Embed {
            image: entry.image.map(|url| EmbedImage {
                content_type: None,
                flags: None,
                height: None,
                placeholder: None,
                placeholder_version: None,
                proxy_url: None,
                url: url.to_owned(),
                width: None,
            }),
            ..embed(entry.title, entry.description)
        })
        .await
}
