//! Error reporting. Without a Sentry DSN errors only reach the container logs.

use sentry::ClientInitGuard;

use crate::config::Config;

/// Starts Sentry when it is configured. Dropping the guard sends what is queued.
pub fn init(config: &Config) -> Option<ClientInitGuard> {
    let mut options = sentry::ClientOptions::new();
    match config.sentry_dsn.as_ref()?.parse() {
        Ok(dsn) => options.dsn = Some(dsn),
        // Reporting is optional, so a broken DSN must not keep the bot down.
        Err(error) => {
            eprintln!("SENTRY_DSN is not valid: {error}");
            return None;
        }
    }
    options.release = config.release.clone().map(Into::into);
    Some(sentry::init(options))
}

/// Logs a failure that is expected or harmless enough not to report.
pub fn log(error: &anyhow::Error) {
    eprintln!("{error:?}");
}

/// Logs an error and, when Sentry is configured, reports it.
pub fn capture(error: &anyhow::Error) {
    log(error);
    sentry::integrations::anyhow::capture_anyhow(error);
}
