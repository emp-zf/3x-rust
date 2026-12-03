//! Database migration runner using sqlx embedded migrations.

use anyhow::Context;
use sqlx::migrate::MigrateDatabase;
use sqlx::{Pool, Sqlite};

/// Run all pending migrations.
pub async fn run(pool: &Pool<Sqlite>) -> anyhow::Result<()> {
    sqlx::migrate!("src/db/migrations")
        .run(pool)
        .await
        .context("Failed to run database migrations")?;
    Ok(())
}
