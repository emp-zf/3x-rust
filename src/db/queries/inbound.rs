use anyhow::Result;
use sqlx::{Pool, Sqlite};

use crate::db::models::Inbound;

/// Fetch all inbounds for a given user.
pub async fn list_by_user(pool: &Pool<Sqlite>, user_id: i64) -> Result<Vec<Inbound>> {
    let inbounds = sqlx::query_as::<_, Inbound>(
        "SELECT * FROM inbounds WHERE user_id = ? ORDER BY id",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(inbounds)
}

/// Fetch a single inbound by ID.
pub async fn get_by_id(pool: &Pool<Sqlite>, id: i64) -> Result<Option<Inbound>> {
    let inbound = sqlx::query_as::<_, Inbound>(
        "SELECT * FROM inbounds WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(inbound)
}

/// Create a new inbound.
pub async fn create(pool: &Pool<Sqlite>, inbound: &Inbound) -> Result<i64> {
    let result = sqlx::query(
        "INSERT INTO inbounds (user_id, protocol, tag, port, listen, settings, \
         stream_settings, sniffing, allocate, remark, up, down, total, enable, expiry_time) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(inbound.user_id)
    .bind(&inbound.protocol)
    .bind(&inbound.tag)
    .bind(inbound.port)
    .bind(&inbound.listen)
    .bind(&inbound.settings)
    .bind(&inbound.stream_settings)
    .bind(&inbound.sniffing)
    .bind(&inbound.allocate)
    .bind(&inbound.remark)
    .bind(inbound.up)
    .bind(inbound.down)
    .bind(inbound.total)
    .bind(inbound.enable)
    .bind(inbound.expiry_time)
    .execute(pool)
    .await?;

    Ok(result.last_insert_rowid())
}

/// Update an existing inbound.
pub async fn update(pool: &Pool<Sqlite>, inbound: &Inbound) -> Result<bool> {
    let rows = sqlx::query(
        "UPDATE inbounds SET protocol = ?, tag = ?, port = ?, listen = ?, \
         settings = ?, stream_settings = ?, sniffing = ?, allocate = ?, \
         remark = ?, up = ?, down = ?, total = ?, enable = ?, expiry_time = ? \
         WHERE id = ?",
    )
    .bind(&inbound.protocol)
    .bind(&inbound.tag)
    .bind(inbound.port)
    .bind(&inbound.listen)
    .bind(&inbound.settings)
    .bind(&inbound.stream_settings)
    .bind(&inbound.sniffing)
    .bind(&inbound.allocate)
    .bind(&inbound.remark)
    .bind(inbound.up)
    .bind(inbound.down)
    .bind(inbound.total)
    .bind(inbound.enable)
    .bind(inbound.expiry_time)
    .bind(inbound.id)
    .execute(pool)
    .await?;

    Ok(rows.rows_affected() > 0)
}

/// Delete an inbound by ID.
pub async fn delete(pool: &Pool<Sqlite>, id: i64) -> Result<bool> {
    let rows = sqlx::query("DELETE FROM inbounds WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(rows.rows_affected() > 0)
}
