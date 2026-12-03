//! Database layer — connection pooling, models, queries, and migrations.

pub mod migrate;
pub mod models;
pub mod queries;

use anyhow::Context;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::Sqlite;

/// Database pool wrapper. Currently SQLite-only; PostgreSQL support is
/// planned and the architecture supports it via sqlx's runtime selection.
#[derive(Clone)]
pub struct DbPool {
    pool: sqlx::Pool<Sqlite>,
}

impl DbPool {
    /// Connect to a SQLite database at the given URL.
    /// URL format: `sqlite:///path/to/db.db` or `sqlite://data/xui.db`
    pub async fn connect(url: &str) -> anyhow::Result<Self> {
        // Parse sqlite:// URL to a file path
        let path = url
            .strip_prefix("sqlite://")
            .unwrap_or(url)
            .to_string();

        let opts = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
            .synchronous(sqlx::sqlite::SqliteSynchronous::Normal);

        let pool = SqlitePoolOptions::new()
            .max_connections(8)
            .connect_with(opts)
            .await
            .context("Failed to create SQLite connection pool")?;

        Ok(Self { pool })
    }

    /// Get a reference to the inner pool for running queries.
    #[must_use]
    pub fn inner(&self) -> &sqlx::Pool<Sqlite> {
        &self.pool
    }
}

// Re-export for convenience
pub use DbPool as Pool;
