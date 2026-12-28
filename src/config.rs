//! Configuration from the environment. In production the host injects these; for
//! local development a `.env` file in the working directory is loaded if present.

use std::env;
use std::path::Path;

use anyhow::{Context, Result};
use sqlx::postgres::PgConnectOptions;

pub struct Config {
    pub discord_token: String,
    pub database: PgConnectOptions,
    /// Error reporting is optional; without a DSN errors only reach the logs.
    pub sentry_dsn: Option<String>,
    pub release: Option<String>,
    /// Where Chromium lives: Alpine's package by default.
    pub chromium_path: String,
}

/// A variable's value, treating an empty one as unset.
fn var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

/// Must run before any thread starts: loading `.env` changes the environment.
pub fn load_env_file() -> Result<()> {
    if Path::new(".env").exists() {
        dotenvy::from_path(".env").context("Could not load .env")?;
    }
    Ok(())
}

/// Without `DATABASE_URL` the standard PGHOST, PGUSER, PGPASSWORD and
/// PGDATABASE variables apply.
pub fn database() -> Result<PgConnectOptions> {
    match var("DATABASE_URL") {
        Some(url) => url.parse().context("DATABASE_URL is not valid"),
        None => Ok(PgConnectOptions::new()),
    }
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            // DISCORD_BOT_TOKEN is what the production service supplies.
            discord_token: var("DISCORD_TOKEN")
                .or_else(|| var("DISCORD_BOT_TOKEN"))
                .context(
                    "The DISCORD_TOKEN or DISCORD_BOT_TOKEN environment variable is required.",
                )?,
            database: database()?,
            sentry_dsn: var("SENTRY_DSN"),
            release: var("RELEASE"),
            chromium_path: var("CHROMIUM_PATH")
                .unwrap_or_else(|| "/usr/bin/chromium-browser".to_owned()),
        })
    }
}
