//! Postgres access. Snowflakes are 64-bit and live in signed bigint columns.
//!
//! Column names come from the schema the original Python bot left behind, so the
//! primary keys are `id_`.

use anyhow::Result;
use sqlx::{PgPool, Row};
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, GuildMarker, RoleMarker, UserMarker},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuildSettings {
    pub bans_sharing_channel_id: Option<Id<ChannelMarker>>,
    pub verification_role_id: Option<Id<RoleMarker>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BansSharingChannel {
    pub guild_id: Id<GuildMarker>,
    pub channel_id: Id<ChannelMarker>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustedModerator {
    pub user_id: Id<UserMarker>,
    pub user_global_name: String,
}

fn to_db<T>(id: Id<T>) -> i64 {
    id.get().cast_signed()
}

fn from_db<T>(id: i64) -> Option<Id<T>> {
    Id::new_checked(id.cast_unsigned())
}

pub async fn get_guild(db: &PgPool, guild: Id<GuildMarker>) -> Result<GuildSettings> {
    let row = sqlx::query(
        "SELECT bans_sharing_channel_id, verification_role_id FROM guilds WHERE id_ = $1",
    )
    .bind(to_db(guild))
    .fetch_optional(db)
    .await?;
    let Some(row) = row else {
        return Ok(GuildSettings::default());
    };
    Ok(GuildSettings {
        bans_sharing_channel_id: row.try_get::<Option<i64>, _>(0)?.and_then(from_db),
        verification_role_id: row.try_get::<Option<i64>, _>(1)?.and_then(from_db),
    })
}

pub async fn set_bans_sharing_channel(
    db: &PgPool,
    guild: Id<GuildMarker>,
    channel: Id<ChannelMarker>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO guilds (id_, bans_sharing_channel_id) VALUES ($1, $2)
         ON CONFLICT (id_) DO UPDATE SET bans_sharing_channel_id = EXCLUDED.bans_sharing_channel_id",
    )
    .bind(to_db(guild))
    .bind(to_db(channel))
    .execute(db)
    .await?;
    Ok(())
}

pub async fn set_verification_role(
    db: &PgPool,
    guild: Id<GuildMarker>,
    role: Id<RoleMarker>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO guilds (id_, verification_role_id) VALUES ($1, $2)
         ON CONFLICT (id_) DO UPDATE SET verification_role_id = EXCLUDED.verification_role_id",
    )
    .bind(to_db(guild))
    .bind(to_db(role))
    .execute(db)
    .await?;
    Ok(())
}

/// Every guild with bans sharing configured, except `exclude`.
pub async fn list_bans_sharing_channels(
    db: &PgPool,
    exclude: Id<GuildMarker>,
) -> Result<Vec<BansSharingChannel>> {
    let rows = sqlx::query_as::<_, (i64, i64)>(
        "SELECT id_, bans_sharing_channel_id FROM guilds
         WHERE bans_sharing_channel_id IS NOT NULL AND id_ <> $1
         ORDER BY id_",
    )
    .bind(to_db(exclude))
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(guild, channel)| {
            Some(BansSharingChannel {
                guild_id: from_db(guild)?,
                channel_id: from_db(channel)?,
            })
        })
        .collect())
}

// Guild bookkeeping. The gateway tells us when the bot joins or leaves, and
// PRIVACY.md promises a server's records go away when it removes the bot.

pub async fn upsert_guild(db: &PgPool, guild: Id<GuildMarker>, name: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO guilds (id_, name) VALUES ($1, $2)
         ON CONFLICT (id_) DO UPDATE SET name = EXCLUDED.name",
    )
    .bind(to_db(guild))
    .bind(name)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete_guild(db: &PgPool, guild: Id<GuildMarker>) -> Result<()> {
    sqlx::query("DELETE FROM bans_sharing_trusted_moderators WHERE guild_id = $1")
        .bind(to_db(guild))
        .execute(db)
        .await?;
    sqlx::query("DELETE FROM guilds WHERE id_ = $1")
        .bind(to_db(guild))
        .execute(db)
        .await?;
    Ok(())
}

pub async fn list_guild_ids(db: &PgPool) -> Result<Vec<Id<GuildMarker>>> {
    let ids: Vec<i64> = sqlx::query_scalar("SELECT id_ FROM guilds")
        .fetch_all(db)
        .await?;
    Ok(ids.into_iter().filter_map(from_db).collect())
}

// Trusted moderators.

/// Returns false when the moderator is already trusted on that guild.
pub async fn add_trusted_moderator(
    db: &PgPool,
    guild: Id<GuildMarker>,
    user: Id<UserMarker>,
    user_global_name: &str,
    created_by: Id<UserMarker>,
) -> Result<bool> {
    // id_ is a surrogate bigserial, and created_at defaults to now(); only the
    // unique constraint on (guild_id, user_id) matters here.
    let result = sqlx::query(
        "INSERT INTO bans_sharing_trusted_moderators
           (created_by, guild_id, user_id, user_global_name)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (guild_id, user_id) DO NOTHING",
    )
    .bind(to_db(created_by))
    .bind(to_db(guild))
    .bind(to_db(user))
    .bind(user_global_name)
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Returns the removed moderator's name, or None when there was nothing to remove.
pub async fn remove_trusted_moderator(
    db: &PgPool,
    guild: Id<GuildMarker>,
    user: Id<UserMarker>,
) -> Result<Option<String>> {
    Ok(sqlx::query_scalar(
        "DELETE FROM bans_sharing_trusted_moderators
         WHERE guild_id = $1 AND user_id = $2
         RETURNING user_global_name",
    )
    .bind(to_db(guild))
    .bind(to_db(user))
    .fetch_optional(db)
    .await?)
}

pub async fn list_trusted_moderators(
    db: &PgPool,
    guild: Id<GuildMarker>,
) -> Result<Vec<TrustedModerator>> {
    let rows = sqlx::query_as::<_, (i64, String)>(
        "SELECT user_id, user_global_name FROM bans_sharing_trusted_moderators
         WHERE guild_id = $1 ORDER BY created_at, user_id",
    )
    .bind(to_db(guild))
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(user, user_global_name)| {
            Some(TrustedModerator {
                user_id: from_db(user)?,
                user_global_name,
            })
        })
        .collect())
}

pub async fn is_trusted_moderator(
    db: &PgPool,
    guild: Id<GuildMarker>,
    user: Id<UserMarker>,
) -> Result<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM bans_sharing_trusted_moderators
         WHERE guild_id = $1 AND user_id = $2)",
    )
    .bind(to_db(guild))
    .bind(to_db(user))
    .fetch_one(db)
    .await?)
}

// Seen bans, so the same ban is never shared twice.

pub async fn has_seen_ban(db: &PgPool, user: Id<UserMarker>) -> Result<bool> {
    Ok(
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM bans_sharing_bans WHERE id_ = $1)")
            .bind(to_db(user))
            .fetch_one(db)
            .await?,
    )
}

/// The width of `bans_sharing_bans.reason`; audit log reasons can be longer.
const REASON_MAX_LENGTH: usize = 500;

/// Claims a ban for sharing, returning false when another server got there
/// first. The insert itself is the lock, so two servers banning the same user at
/// once cannot both go on to share it.
pub async fn claim_ban(
    db: &PgPool,
    user: Id<UserMarker>,
    created_by: Id<UserMarker>,
    reason: Option<&str>,
) -> Result<bool> {
    let reason: Option<String> = reason.map(|text| text.chars().take(REASON_MAX_LENGTH).collect());
    // id_ here is the banned user's snowflake, which is what makes the table
    // deduplicate by user.
    let result = sqlx::query(
        "INSERT INTO bans_sharing_bans (id_, reason, created_by)
         VALUES ($1, $2, $3)
         ON CONFLICT (id_) DO NOTHING",
    )
    .bind(to_db(user))
    .bind(reason)
    .bind(to_db(created_by))
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Releases a claim. Used when posting the notice fails: leaving the row behind
/// would mark the ban shared everywhere while nobody was ever told about it.
pub async fn release_ban(db: &PgPool, user: Id<UserMarker>) -> Result<()> {
    sqlx::query("DELETE FROM bans_sharing_bans WHERE id_ = $1")
        .bind(to_db(user))
        .execute(db)
        .await?;
    Ok(())
}
