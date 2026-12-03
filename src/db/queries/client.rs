use anyhow::Result;
use sqlx::{Pool, Sqlite};

use crate::db::models::Client;

/// Fetch all clients for a given inbound.
pub async fn list_by_inbound(pool: &Pool<Sqlite>, inbound_id: i64) -> Result<Vec<Client>> {
    let clients = sqlx::query_as::<_, Client>(
        "SELECT * FROM clients WHERE inbound_id = ? ORDER BY id",
    )
    .bind(inbound_id)
    .fetch_all(pool)
    .await?;
    Ok(clients)
}

/// Fetch a single client by ID.
pub async fn get_by_id(pool: &Pool<Sqlite>, id: i64) -> Result<Option<Client>> {
    let client = sqlx::query_as::<_, Client>(
        "SELECT * FROM clients WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(client)
}

/// Create a new client.
pub async fn create(pool: &Pool<Sqlite>, client: &Client) -> Result<i64> {
    let result = sqlx::query(
        "INSERT INTO clients (inbound_id, email, uuid, flow, settings, \
         up, down, total, enable, expiry_time, telegram_id, sub_id) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(client.inbound_id)
    .bind(&client.email)
    .bind(&client.uuid)
    .bind(&client.flow)
    .bind(&client.settings)
    .bind(client.up)
    .bind(client.down)
    .bind(client.total)
    .bind(client.enable)
    .bind(client.expiry_time)
    .bind(client.telegram_id)
    .bind(&client.sub_id)
    .execute(pool)
    .await?;

    Ok(result.last_insert_rowid())
}

/// Delete a client by ID.
pub async fn delete(pool: &Pool<Sqlite>, id: i64) -> Result<bool> {
    let rows = sqlx::query("DELETE FROM clients WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(rows.rows_affected() > 0)
}
