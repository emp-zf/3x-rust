use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Protocol types supported by sing-box.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Vless,
    Vmess,
    Trojan,
    Shadowsocks,
    WireGuard,
    Hysteria2,
    TUIC,
    Http,
    Socks,
    Mixed,
    Tunnel,
    #[serde(rename = "mtproto")]
    MTProto,
    #[serde(rename = "masque")]
    MASQUE,
}

/// Xray/sing-box inbound configuration.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Inbound {
    pub id: i64,
    pub user_id: i64,
    pub protocol: String,
    pub tag: String,
    pub port: i32,
    pub listen: Option<String>,

    /// Protocol-specific settings JSON
    pub settings: String,
    /// Stream/transport settings JSON
    pub stream_settings: Option<String>,
    /// Sniffing config JSON
    pub sniffing: Option<String>,
    /// Allocation strategy JSON
    pub allocate: Option<String>,

    pub remark: String,
    pub up: i64,
    pub down: i64,
    pub total: i64,
    pub enable: bool,
    pub expiry_time: i64,

    // Client stats stored as JSON blob
    pub client_stats: Option<String>,

    pub created_at: String,
    pub updated_at: String,
}
