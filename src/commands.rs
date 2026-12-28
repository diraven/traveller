//! Command definitions, registered with Discord on every start.

use twilight_model::application::command::{
    Command, CommandOption, CommandOptionType, CommandType,
};
use twilight_model::application::interaction::InteractionContextType;
use twilight_model::channel::ChannelType;
use twilight_model::guild::Permissions;
use twilight_model::id::Id;
use twilight_model::oauth::ApplicationIntegrationType;

use crate::faq_entries::FAQ_ENTRIES;

pub const FAQ: &str = "faq";
pub const SLAP: &str = "slap";
pub const RUSNI_PYZDA: &str = "rusni_pyzda";
pub const VERIFICATION: &str = "verification";
pub const VERIFY: &str = "verify";
pub const BANS_SHARING: &str = "bans_sharing";
/// Right-click a user, "Apps", share their ban. Same as `/bans_sharing share`.
pub const SHARE_BAN_USER: &str = "Поширити бан";
pub const KUDOS_GIVE: &str = "kudos";
pub const KUDOS_GIVE_USER: &str = "Вручити досягнення";
pub const KUDOS_SHOW: &str = "kudos_show";

/// Every command is installed on servers only and usable inside servers only.
fn command(kind: CommandType, name: &str, description: &str) -> Command {
    #[allow(deprecated)]
    Command {
        application_id: None,
        contexts: Some(vec![InteractionContextType::Guild]),
        default_member_permissions: None,
        description: description.to_owned(),
        description_localizations: None,
        dm_permission: None,
        guild_id: None,
        id: None,
        integration_types: Some(vec![ApplicationIntegrationType::GuildInstall]),
        kind,
        name: name.to_owned(),
        name_localizations: None,
        nsfw: None,
        options: Vec::new(),
        // Discord assigns its own.
        version: Id::new(1),
    }
}

fn chat(name: &str, description: &str, options: Vec<CommandOption>) -> Command {
    Command {
        options,
        ..command(CommandType::ChatInput, name, description)
    }
}

fn option(kind: CommandOptionType, name: &str, description: &str) -> CommandOption {
    CommandOption {
        autocomplete: None,
        channel_types: None,
        choices: None,
        description: description.to_owned(),
        description_localizations: None,
        file_types: None,
        kind,
        max_length: None,
        max_value: None,
        min_length: None,
        min_value: None,
        name: name.to_owned(),
        name_localizations: None,
        options: None,
        required: None,
    }
}

fn required(kind: CommandOptionType, name: &str, description: &str) -> CommandOption {
    CommandOption {
        required: Some(true),
        ..option(kind, name, description)
    }
}

fn subcommand(name: &str, description: &str, options: Vec<CommandOption>) -> CommandOption {
    CommandOption {
        options: Some(options),
        ..option(CommandOptionType::SubCommand, name, description)
    }
}

fn verification() -> Command {
    Command {
        default_member_permissions: Some(Permissions::ADMINISTRATOR),
        ..chat(
            VERIFICATION,
            "Верифікація",
            vec![
                subcommand(
                    "set_role",
                    "Налаштувати роль верифікації",
                    vec![required(
                        CommandOptionType::Role,
                        "role",
                        "Роль, яку отримують верифіковані учасники",
                    )],
                ),
                subcommand(
                    "check_config",
                    "Перевірити налаштування верифікації",
                    Vec::new(),
                ),
            ],
        )
    }
}

fn bans_sharing() -> Command {
    // A snowflake rather than a user option: the moderator being trusted is by
    // definition from another server, and a user picker only lists members of
    // this one.
    let moderator = || {
        vec![required(
            CommandOptionType::String,
            "user_id",
            "Ідентифікатор модератора з іншого сервера",
        )]
    };
    Command {
        default_member_permissions: Some(Permissions::BAN_MEMBERS),
        ..chat(
            BANS_SHARING,
            "Шаринг банів",
            vec![
                subcommand(
                    "share",
                    "Поширити бан на інші сервери",
                    vec![
                        required(CommandOptionType::User, "user", "Забанений користувач"),
                        CommandOption {
                            max_length: Some(500),
                            ..option(CommandOptionType::String, "reason", "Причина бану")
                        },
                    ],
                ),
                subcommand(
                    "set_channel",
                    "Налаштувати канал сповіщень",
                    vec![CommandOption {
                        channel_types: Some(vec![ChannelType::GuildText]),
                        ..required(
                            CommandOptionType::Channel,
                            "channel",
                            "Канал для сповіщень про бани",
                        )
                    }],
                ),
                subcommand(
                    "check_config",
                    "Перевірити налаштування шарингу банів",
                    Vec::new(),
                ),
                subcommand(
                    "add_trusted_moderator",
                    "Зробити модератора довіреним",
                    moderator(),
                ),
                subcommand(
                    "remove_trusted_moderator",
                    "Прибрати модератора з довірених",
                    moderator(),
                ),
            ],
        )
    }
}

pub fn all() -> Vec<Command> {
    vec![
        chat(
            FAQ,
            "ЧаПи",
            FAQ_ENTRIES
                .iter()
                .map(|entry| subcommand(entry.name, entry.title, Vec::new()))
                .collect(),
        ),
        chat(
            SLAP,
            "Йой!",
            vec![required(CommandOptionType::User, "member", "Кого")],
        ),
        chat(RUSNI_PYZDA, "Втрати РФ станом на сьогодні.", Vec::new()),
        verification(),
        chat(
            VERIFY,
            "Верифікувати користувача",
            vec![required(
                CommandOptionType::User,
                "member",
                "Кого верифікувати",
            )],
        ),
        bans_sharing(),
        Command {
            default_member_permissions: Some(Permissions::BAN_MEMBERS),
            ..command(CommandType::User, SHARE_BAN_USER, "")
        },
        // The rest is asked in a form.
        chat(
            KUDOS_GIVE,
            "Вручити досягнення",
            vec![required(CommandOptionType::User, "member", "Кому")],
        ),
        command(CommandType::User, KUDOS_GIVE_USER, ""),
        chat(
            KUDOS_SHOW,
            "Показати досягнення за посиланням",
            vec![required(
                CommandOptionType::String,
                "link",
                "Посилання на kudos",
            )],
        ),
    ]
}
