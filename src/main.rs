use std::process::ExitCode;

use anyhow::{Result, anyhow, bail};
use sqlx::PgPool;
use traveller::config::{self, Config};
use traveller::{bot, errors, migrate};

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            errors::log(&error);
            ExitCode::FAILURE
        }
    }
}

fn start() -> Result<()> {
    config::load_env_file()?;
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .map_err(|_| anyhow!("A TLS provider is already installed."))?;
    let runtime = tokio::runtime::Runtime::new()?;
    match std::env::args().nth(1).as_deref() {
        None => {
            let config = Config::from_env()?;
            // Dropped last, so that what the bot fails with still gets sent.
            let _sentry = errors::init(&config);
            let result = runtime.block_on(async {
                let discord = twilight_http::Client::new(config.discord_token.clone());
                bot::run(config, discord).await
            });
            // Handlers still running are abandoned: the host is about to kill us.
            runtime.shutdown_background();
            if let Err(error) = &result {
                sentry::integrations::anyhow::capture_anyhow(error);
            }
            result
        }
        Some("migrate") => runtime.block_on(async {
            let db = PgPool::connect_with(config::database()?).await?;
            let applied = migrate::migrate(&db).await?;
            if applied.is_empty() {
                println!("Nothing to apply.");
            } else {
                println!("Applied: {}", applied.join(", "));
            }
            Ok(())
        }),
        Some(other) => bail!("Unknown command {other}. The only one is migrate."),
    }
}
