use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Admin user for the panel.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    /// Argon2id password hash
    pub password: String,
    pub login_epoch: i64,
}
