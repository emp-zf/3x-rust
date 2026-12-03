use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// A proxy client/user attached to an inbound.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Client {
    pub id: i64,
    pub inbound_id: i64,
    pub email: String,
    pub uuid: String,
    pub flow: Option<String>,

    /// Protocol-specific settings JSON
    pub settings: Option<String>,

    pub up: i64,
    pub down: i64,
    pub total: i64,
    pub enable: bool,
    pub expiry_time: i64,
    pub telegram_id: Option<i64>,
    pub sub_id: Option<String>,

    pub created_at: String,
    pub updated_at: String,
}
