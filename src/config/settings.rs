use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;

use serde::Deserialize;

/// Runtime configuration for 3x-rust.
///
/// Loaded from environment variables (XUI_* prefix) or `.env` file.
/// All fields have sensible defaults.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Settings {
    // ---- Database ----
    pub database_url: String,

    // ---- HTTP Panel ----
    pub bind_addr: SocketAddr,
    pub base_path: String,
    pub session_secret: String,

    // ---- sing-box ----
    pub singbox_bin: String,
    pub singbox_config_path: PathBuf,
    pub singbox_api_addr: SocketAddr,

    // ---- TLS ----
    pub tls_cert_path: Option<PathBuf>,
    pub tls_key_path: Option<PathBuf>,

    // ---- Telegram ----
    pub telegram_bot_token: Option<String>,

    // ---- Logging ----
    pub log_level: String,
    pub log_file: Option<PathBuf>,

    // ---- Cron ----
    pub stats_interval_secs: u64,
    pub backup_interval_secs: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            database_url: "sqlite://data/xui.db".into(),
            bind_addr: "127.0.0.1:2053".parse().unwrap(),
            base_path: "/".into(),
            session_secret: String::new(),
            singbox_bin: "sing-box".into(),
            singbox_config_path: PathBuf::from("data/sing-box"),
            singbox_api_addr: "127.0.0.1:9090".parse().unwrap(),
            tls_cert_path: None,
            tls_key_path: None,
            telegram_bot_token: None,
            log_level: "info".into(),
            log_file: None,
            stats_interval_secs: 10,
            backup_interval_secs: 86400,
        }
    }
}

impl Settings {
    /// Load settings from `.env` file + environment variables.
    /// Environment variables with the `XUI_` prefix take precedence.
    pub fn load(path: &str) -> anyhow::Result<Self> {
        // Load .env file if it exists
        let _ = dotenvy::from_filename(path);

        let mut s = Self::default();

        // Read each field from env var XUI_<FIELD_NAME>
        macro_rules! env_or {
            ($field:ident, $env:literal) => {
                if let Ok(val) = std::env::var(concat!("XUI_", $env)) {
                    s.$field = val;
                }
            };
        }

        // String fields
        env_or!(database_url, "DATABASE_URL");
        env_or!(base_path, "BASE_PATH");
        env_or!(session_secret, "SESSION_SECRET");
        env_or!(singbox_bin, "SINGBOX_BIN");
        env_or!(log_level, "LOG_LEVEL");

        // Option<String> fields (env var may not be set)
        if let Ok(val) = std::env::var("XUI_TELEGRAM_BOT_TOKEN") {
            s.telegram_bot_token = Some(val);
        }

        // PathBuf fields
        if let Ok(val) = std::env::var("XUI_SINGBOX_CONFIG_PATH") {
            s.singbox_config_path = PathBuf::from(val);
        }
        if let Ok(val) = std::env::var("XUI_TLS_CERT_PATH") {
            s.tls_cert_path = Some(PathBuf::from(val));
        }
        if let Ok(val) = std::env::var("XUI_TLS_KEY_PATH") {
            s.tls_key_path = Some(PathBuf::from(val));
        }
        if let Ok(val) = std::env::var("XUI_LOG_FILE") {
            s.log_file = Some(PathBuf::from(val));
        }

        // SocketAddr fields
        if let Ok(val) = std::env::var("XUI_BIND_ADDR") {
            s.bind_addr = SocketAddr::from_str(&val)
                .map_err(|e| anyhow::anyhow!("Invalid XUI_BIND_ADDR '{val}': {e}"))?;
        }
        if let Ok(val) = std::env::var("XUI_SINGBOX_API_ADDR") {
            s.singbox_api_addr = SocketAddr::from_str(&val)
                .map_err(|e| anyhow::anyhow!("Invalid XUI_SINGBOX_API_ADDR '{val}': {e}"))?;
        }

        // u64 fields
        if let Ok(val) = std::env::var("XUI_STATS_INTERVAL_SECS") {
            s.stats_interval_secs = val.parse()
                .map_err(|e| anyhow::anyhow!("Invalid XUI_STATS_INTERVAL_SECS '{val}': {e}"))?;
        }
        if let Ok(val) = std::env::var("XUI_BACKUP_INTERVAL_SECS") {
            s.backup_interval_secs = val.parse()
                .map_err(|e| anyhow::anyhow!("Invalid XUI_BACKUP_INTERVAL_SECS '{val}': {e}"))?;
        }

        Ok(s)
    }

    /// Apply CLI overrides on top of loaded settings.
    #[must_use]
    pub fn apply_overrides(
        mut self,
        database_url: Option<String>,
        singbox_bin: Option<String>,
        bind_addr: SocketAddr,
    ) -> Self {
        if let Some(url) = database_url {
            self.database_url = url;
        }
        if let Some(bin) = singbox_bin {
            self.singbox_bin = bin;
        }
        self.bind_addr = bind_addr;
        self
    }
}
