//! Database backup and restore functionality.

use std::path::Path;

use anyhow::{Context, Result};
use chrono::Utc;
use tokio::fs;

/// Create a backup of the SQLite database.
///
/// # Arguments
/// * `db_path` - Path to the current SQLite database
/// * `backup_dir` - Directory to store backups in
///
/// # Returns
/// Path to the created backup file.
pub async fn backup_database(db_path: &str, backup_dir: &str) -> Result<String> {
    fs::create_dir_all(backup_dir).await?;

    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let backup_name = format!("xui_backup_{timestamp}.db");
    let backup_path = Path::new(backup_dir).join(&backup_name);

    // Copy the SQLite file (safe for WAL mode with checkpoint)
    fs::copy(db_path, &backup_path)
        .await
        .context(format!("Failed to copy database to {:?}", backup_path))?;

    Ok(backup_path.to_string_lossy().to_string())
}

/// Restore a database from a backup file.
///
/// # Arguments
/// * `backup_path` - Path to the backup file
/// * `db_path` - Target path for the database
pub async fn restore_database(backup_path: &str, db_path: &str) -> Result<()> {
    fs::copy(backup_path, db_path)
        .await
        .context(format!("Failed to restore database from {backup_path}"))?;

    Ok(())
}
