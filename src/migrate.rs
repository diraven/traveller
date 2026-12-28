//! A minimal forward-only migration runner: every `.sql` file in `migrations/`
//! is applied once, in filename order, inside a transaction, and recorded in
//! `schema_migrations`.
//!
//! The bot runs this at startup, so a deploy never needs a separate step. It can
//! also be run on its own with `traveller migrate`.

use std::fs;

use anyhow::{Context, Result};
use sqlx::{AssertSqlSafe, PgPool};

const MIGRATIONS_DIR: &str = "migrations";

pub async fn migrate(db: &PgPool) -> Result<Vec<String>> {
    sqlx::raw_sql(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
           name text PRIMARY KEY,
           applied_at timestamptz NOT NULL DEFAULT now()
         )",
    )
    .execute(db)
    .await?;
    let applied: Vec<String> = sqlx::query_scalar("SELECT name FROM schema_migrations")
        .fetch_all(db)
        .await?;

    let mut files = Vec::new();
    for entry in fs::read_dir(MIGRATIONS_DIR).context("Could not read migrations/")? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.ends_with(".sql") && !applied.contains(&name) {
            files.push(name);
        }
    }
    files.sort();

    for file in &files {
        apply(db, file)
            .await
            .with_context(|| format!("Migration {file} failed"))?;
    }
    Ok(files)
}

async fn apply(db: &PgPool, file: &str) -> Result<()> {
    let sql = fs::read_to_string(format!("{MIGRATIONS_DIR}/{file}"))?;
    // Dropping the transaction before the commit rolls it back.
    let mut transaction = db.begin().await?;
    // Our own files, never user input.
    sqlx::raw_sql(AssertSqlSafe(sql))
        .execute(&mut *transaction)
        .await?;
    sqlx::query("INSERT INTO schema_migrations (name) VALUES ($1)")
        .bind(file)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(())
}
