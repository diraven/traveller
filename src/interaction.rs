//! An interaction from a server the bot is in, and the ways to answer it.

use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context as _, Result};
use twilight_model::application::interaction::application_command::{
    CommandData, CommandDataOption, CommandOptionValue,
};
use twilight_model::application::interaction::message_component::MessageComponentInteractionData;
use twilight_model::application::interaction::modal::{
    ModalInteractionComponent, ModalInteractionData,
};
use twilight_model::application::interaction::{
    Interaction as ApiInteraction, InteractionData, InteractionMember,
};
use twilight_model::channel::Message;
use twilight_model::channel::message::component::Component;
use twilight_model::channel::message::{AllowedMentions, Embed, MessageFlags};
use twilight_model::guild::Permissions;
use twilight_model::http::attachment::Attachment;
use twilight_model::http::interaction::{
    InteractionResponse, InteractionResponseData, InteractionResponseType,
};
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, GuildMarker, InteractionMarker, RoleMarker, UserMarker},
};
use twilight_model::user::User;

use crate::context::Ctx;
use crate::discord::{call, error_embed};
use crate::guilds::grants;

/// What to show: a new message, or the parts of an old one to replace.
#[derive(Clone, Debug, Default)]
pub struct Payload {
    pub content: Option<String>,
    pub embeds: Option<Vec<Embed>>,
    pub components: Option<Vec<Component>>,
    pub attachments: Vec<Attachment>,
    pub allowed_mentions: Option<AllowedMentions>,
    /// Whether only the user who asked sees it.
    pub ephemeral: bool,
}

impl From<Embed> for Payload {
    fn from(embed: Embed) -> Self {
        Self {
            embeds: Some(vec![embed]),
            ..Self::default()
        }
    }
}

impl Payload {
    pub fn with_components(self, components: Vec<Component>) -> Self {
        Self {
            components: Some(components),
            ..self
        }
    }

    fn flags(&self) -> Option<MessageFlags> {
        self.ephemeral.then_some(MessageFlags::EPHEMERAL)
    }

    fn into_response(self) -> InteractionResponseData {
        InteractionResponseData {
            flags: self.flags(),
            content: self.content,
            embeds: self.embeds,
            components: self.components,
            allowed_mentions: self.allowed_mentions,
            ..InteractionResponseData::default()
        }
    }
}

pub fn ephemeral_error(title: &str, description: impl Into<String>) -> Payload {
    Payload {
        ephemeral: true,
        ..error_embed(title, description).into()
    }
}

pub struct Interaction {
    pub ctx: Ctx,
    pub guild_id: Id<GuildMarker>,
    pub guild_name: String,
    /// Whoever used the command, button or form.
    pub user: User,
    pub roles: Vec<Id<RoleMarker>>,
    pub data: InteractionData,
    /// The message a button sits on.
    message: Option<Message>,
    permissions: Permissions,
    id: Id<InteractionMarker>,
    token: String,
    acknowledged: AtomicBool,
}

impl Interaction {
    /// None for anything outside a server the bot knows.
    pub fn new(ctx: Ctx, interaction: ApiInteraction) -> Option<Self> {
        let guild_id = interaction.guild_id?;
        let guild = ctx.guilds.get(guild_id)?;
        let member = interaction.member?;
        Some(Self {
            guild_id,
            guild_name: guild.name.unwrap_or_default(),
            user: member.user?,
            roles: member.roles,
            permissions: member.permissions.unwrap_or(Permissions::empty()),
            data: interaction.data?,
            message: interaction.message,
            id: interaction.id,
            token: interaction.token,
            acknowledged: AtomicBool::new(false),
            ctx,
        })
    }

    /// Whether whoever used it holds a permission in the channel it was used in.
    pub fn allowed(&self, wanted: Permissions) -> bool {
        grants(self.permissions, wanted)
    }

    // Command options. Discord checks the required ones, so a missing one is a
    // mismatch between the command's definition and its handler.

    fn command(&self) -> Option<&CommandData> {
        match &self.data {
            InteractionData::ApplicationCommand(command) => Some(command),
            _ => None,
        }
    }

    /// The subcommand's name, or "" for a command without any.
    pub fn subcommand(&self) -> &str {
        match self.command().and_then(|command| command.options.first()) {
            Some(CommandDataOption {
                name,
                value: CommandOptionValue::SubCommand(_),
            }) => name,
            _ => "",
        }
    }

    fn option(&self, name: &str) -> Option<&CommandOptionValue> {
        let mut options = &self.command()?.options;
        if let Some(CommandDataOption {
            value: CommandOptionValue::SubCommand(nested),
            ..
        }) = options.first()
        {
            options = nested;
        }
        options
            .iter()
            .find(|option| option.name == name)
            .map(|option| &option.value)
    }

    pub fn string_option(&self, name: &str) -> Option<&str> {
        match self.option(name)? {
            CommandOptionValue::String(text) => Some(text),
            _ => None,
        }
    }

    pub fn required_string(&self, name: &str) -> Result<&str> {
        self.string_option(name)
            .with_context(|| format!("Missing required option {name}."))
    }

    pub fn required_role(&self, name: &str) -> Result<Id<RoleMarker>> {
        match self.option(name) {
            Some(CommandOptionValue::Role(id)) => Ok(*id),
            _ => Err(anyhow::anyhow!("Missing required option {name}.")),
        }
    }

    pub fn required_channel(&self, name: &str) -> Result<Id<ChannelMarker>> {
        match self.option(name) {
            Some(CommandOptionValue::Channel(id)) => Ok(*id),
            _ => Err(anyhow::anyhow!("Missing required option {name}.")),
        }
    }

    pub fn required_user(&self, name: &str) -> Result<&User> {
        match self.option(name) {
            Some(CommandOptionValue::User(id)) => self.resolved_user(*id),
            _ => None,
        }
        .with_context(|| format!("Missing required option {name}."))
    }

    /// The user a menu command was used on.
    pub fn target_user(&self) -> Result<&User> {
        self.command()
            .and_then(|command| command.target_id)
            .and_then(|id| self.resolved_user(id.cast()))
            .context("Missing the command's target.")
    }

    fn resolved_user(&self, id: Id<UserMarker>) -> Option<&User> {
        self.command()?.resolved.as_ref()?.users.get(&id)
    }

    /// A picked user as a member, or None when they are not on the server.
    pub fn resolved_member(&self, id: Id<UserMarker>) -> Option<&InteractionMember> {
        self.command()?.resolved.as_ref()?.members.get(&id)
    }

    // Buttons and forms.

    fn component(&self) -> Option<&MessageComponentInteractionData> {
        match &self.data {
            InteractionData::MessageComponent(component) => Some(component),
            _ => None,
        }
    }

    /// The first embed of the message the button sits on.
    pub fn message_embed(&self) -> Option<&Embed> {
        self.message.as_ref()?.embeds.first()
    }

    /// Whether the clicked button was disabled. Discord sends the message as the
    /// clicking client had it, so this is the state a stale click carries.
    pub fn button_disabled(&self) -> bool {
        let (Some(message), Some(clicked)) = (&self.message, self.component()) else {
            return false;
        };
        message
            .components
            .iter()
            .filter_map(|component| match component {
                Component::ActionRow(row) => Some(&row.components),
                _ => None,
            })
            .flatten()
            .any(|component| {
                matches!(component, Component::Button(button)
                    if button.disabled && button.custom_id.as_ref() == Some(&clicked.custom_id))
            })
    }

    pub fn form(&self) -> Option<&ModalInteractionData> {
        match &self.data {
            InteractionData::ModalSubmit(form) => Some(form),
            _ => None,
        }
    }

    /// The value of a form's field: the text typed in or the option picked.
    pub fn form_value(&self, custom_id: &str) -> Option<&str> {
        self.form()?.components.iter().find_map(|component| {
            let ModalInteractionComponent::Label(label) = component else {
                return None;
            };
            match &*label.component {
                ModalInteractionComponent::TextInput(input) if input.custom_id == custom_id => {
                    Some(input.value.as_str())
                }
                ModalInteractionComponent::StringSelect(select)
                    if select.custom_id == custom_id =>
                {
                    select.values.first().map(String::as_str)
                }
                _ => None,
            }
        })
    }

    // Answers. Discord wants the first one within three seconds; after a
    // deferral or a reply, edits and follow-ups can take fifteen minutes.

    async fn respond(
        &self,
        kind: InteractionResponseType,
        data: Option<InteractionResponseData>,
    ) -> Result<()> {
        let response = InteractionResponse { kind, data };
        let client = self.ctx.discord.interaction(self.ctx.application);
        call(|| client.create_response(self.id, &self.token, &response)).await?;
        self.acknowledged.store(true, Ordering::Relaxed);
        Ok(())
    }

    pub async fn reply(&self, payload: impl Into<Payload>) -> Result<()> {
        self.respond(
            InteractionResponseType::ChannelMessageWithSource,
            Some(payload.into().into_response()),
        )
        .await
    }

    pub async fn defer_reply(&self) -> Result<()> {
        self.respond(
            InteractionResponseType::DeferredChannelMessageWithSource,
            None,
        )
        .await
    }

    /// Changes the message the button sits on.
    pub async fn update(&self, payload: Payload) -> Result<()> {
        self.respond(
            InteractionResponseType::UpdateMessage,
            Some(payload.into_response()),
        )
        .await
    }

    pub async fn defer_update(&self) -> Result<()> {
        self.respond(InteractionResponseType::DeferredUpdateMessage, None)
            .await
    }

    pub async fn show_form(&self, form: InteractionResponseData) -> Result<()> {
        self.respond(InteractionResponseType::Modal, Some(form))
            .await
    }

    /// Changes the reply, or the message the button sits on.
    pub async fn edit_reply(&self, payload: impl Into<Payload>) -> Result<()> {
        let payload = payload.into();
        let client = self.ctx.discord.interaction(self.ctx.application);
        call(|| {
            let mut request = client
                .update_response(&self.token)
                .attachments(&payload.attachments);
            if let Some(content) = &payload.content {
                request = request.content(Some(content));
            }
            if let Some(embeds) = &payload.embeds {
                request = request.embeds(Some(embeds));
            }
            if let Some(components) = &payload.components {
                request = request.components(Some(components));
            }
            if payload.allowed_mentions.is_some() {
                request = request.allowed_mentions(payload.allowed_mentions.as_ref());
            }
            request
        })
        .await?;
        Ok(())
    }

    /// Tells the user privately that something went wrong, whatever state the
    /// answer is in.
    pub async fn report(&self, description: String) -> Result<()> {
        let payload = ephemeral_error("Помилка", description);
        if !self.acknowledged.load(Ordering::Relaxed) {
            return self.reply(payload).await;
        }
        let client = self.ctx.discord.interaction(self.ctx.application);
        let embeds = payload.embeds.unwrap_or_default();
        call(|| {
            client
                .create_followup(&self.token)
                .embeds(&embeds)
                .flags(MessageFlags::EPHEMERAL)
        })
        .await?;
        Ok(())
    }

    /// Answers someone who lacks the permission a command or button needs.
    pub async fn refuse(&self) -> Result<()> {
        self.reply(ephemeral_error("Помилка", "Відсутній доступ."))
            .await
    }
}
