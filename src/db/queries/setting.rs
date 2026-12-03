use anyhow::Result;
use sqlx::{Pool, Sqlite};

use crate::db::models::Setting;

/// Fetch a setting by key.
pub async fn get(pool: &Pool<Sqlite>, key: &str) -> Result<Option<String>> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT value FROM settings WHERE `key` = ?",
    )
    .bind(key)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| r.0))
}

/// Set a setting value (upsert).
pub async fn set(pool: &Pool<Sqlite>, key: &str, value: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO settings (`key`, value) VALUES (?, ?) \
         ON CONFLICT(`key`) DO UPDATE SET value = excluded.value",
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}
