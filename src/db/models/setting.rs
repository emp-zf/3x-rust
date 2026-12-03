use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Key-value panel settings.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Setting {
    pub id: i64,
    pub key: String,
    pub value: String,
}
