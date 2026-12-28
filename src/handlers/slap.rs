use anyhow::Result;
use rand::seq::IndexedRandom;
use twilight_model::channel::message::Embed;
use twilight_model::id::{Id, marker::UserMarker};

use crate::discord::{color, embed, user_mention};
use crate::interaction::Interaction;

/// `{actor}` and `{target}` are replaced with user mentions.
pub const SLAP_TEMPLATES: &[&str] = &[
    "{actor} прикладає {target} по спині величезним сомом.",
    "{actor} демонструє {target} щорічну заяву Арестовича на звільнення.",
    "{actor} щось кричить {target} на вухо.",
    "{actor} уважно дивиться {target} в очі.",
    "{actor} хизується електрохарчуванням перед {target}.",
    r#"{actor} шепоче {target} на вухо "русні пизда"."#,
    "{actor} шепоче {target} на вухо що стало краще.",
    "{actor} шепоче {target} на вухо що стало гірше.",
    r#"{actor} показує {target} пальцем на напис "зрада"."#,
    r#"{actor} показує {target} пальцем на напис "перемога"."#,
    r#"{actor} показує {target} пальцем на напис "переможна зрада"."#,
    r#"{actor} показує {target} пальцем на напис "зраджена перемога"."#,
    r#"{actor} показує {target} пальцем на напис "зрадоперемога"."#,
    "{actor} підозріло зиркає на {target}.",
    "{actor} тихенько ліпить слоупока {target} на спину.",
    "{actor} бідкається, {target} розводить руками.",
    r#"{actor} каже {target} "Це ж було вже!"."#,
    "{actor} вмовляє {target} проголосувати за Ляшка.",
    "{actor} демонструє свої музичні здібності. {target} плаче.",
    "{actor} демонструє свої вокальні здібності. {target} плаче.",
    r#"{actor} демонструє супер сайян. {target} каже "ок"."#,
    "{actor} конем б'є короля у {target}. Це гол.",
    "{actor} п'є чай з молоком. {target} каже що це мєрзость.",
    "{actor} робить {target} комплімент. Це надзвичайно ефективно!",
    "{actor} обіймає {target}. Всі інші заздрять.",
    "{actor} нагадує {target} що пора на завод.",
    "{actor} пропонує {target} виміряти довжину мосту.",
    "{actor} пропонує {target} розкрутитися.",
    "{actor} slaps {target} around with small 50Lbs Linux manual.",
    "{actor} пропонує {target} зупинитися і послухати.",
    "{actor} просить {target} покликати його мішок з м'ясом.",
];

pub fn render(template: &str, actor: Id<UserMarker>, target: Id<UserMarker>) -> String {
    template
        .replacen("{actor}", &user_mention(actor), 1)
        .replacen("{target}", &user_mention(target), 1)
}

pub async fn slap(interaction: &Interaction) -> Result<()> {
    let template = SLAP_TEMPLATES
        .choose(&mut rand::rng())
        .expect("there are templates");
    let target = interaction.required_user("member")?.id;
    interaction
        .reply(Embed {
            color: Some(color::BLUE),
            ..embed("Йой!", render(template, interaction.user.id, target))
        })
        .await
}
