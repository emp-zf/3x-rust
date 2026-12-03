use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// SNI/fallback host configuration for an inbound.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Host {
    pub id: i64,
    pub inbound_id: i64,
    pub remark: String,
    pub address: String,
    pub port: i32,
    pub path: Option<String>,
    pub sni: Option<String>,
    pub host: Option<String>,
    pub alpn: Option<String>,
    pub fingerprint: Option<String>,
    pub security: Option<String>,

    pub created_at: String,
    pub updated_at: String,
}
