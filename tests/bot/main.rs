/// Ends a test that needs a database when there is none.
macro_rules! require {
    ($option:expr) => {
        match $option {
            Some(value) => value,
            None => return,
        }
    };
}

mod bans_sharing;
mod commands;
mod confirm;
mod database;
mod guilds;
mod kudos;
mod process;
mod retries;
mod share;
mod support;
mod verification;
