use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::Context;
use serde::Deserialize;

/// Runtime configuration for 3x-rust.
///
/// Loaded from environment variables or `.env` file.
/// All fields have sensible defaults.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Settings {
    // ---- Database ----
    /// Database URL (sqlite://path or postgres://user:pass@host/db)
    pub database_url: String,

    // ---- HTTP Panel ----
    /// Address the panel HTTP server binds to
    pub bind_addr: SocketAddr,

    /// Base path for the web UI (e.g. "/panel")
    pub base_path: String,

    /// Secret key for session encryption (auto-generated if empty)
    pub session_secret: String,

    // ---- sing-box ----
    /// Path to the sing-box binary
    pub singbox_bin: String,

    /// Path to the sing-box config directory
    pub singbox_config_path: PathBuf,

    /// sing-box API listen address (for traffic stats)
    pub singbox_api_addr: SocketAddr,

    // ---- TLS / HTTPS ----
    /// Path to TLS certificate (optional)
    pub tls_cert_path: Option<PathBuf>,
    /// Path to TLS key (optional)
    pub tls_key_path: Option<PathBuf>,

    // ---- Telegram Bot ----
    /// Telegram bot token (optional)
    pub telegram_bot_token: Option<String>,

    // ---- Logging ----
    /// Log level (trace, debug, info, warn, error)
    pub log_level: String,

    /// Log file path (empty = stderr)
    pub log_file: Option<PathBuf>,

    // ---- Cron ----
    /// Interval (seconds) for traffic stats collection
    pub stats_interval_secs: u64,

    /// Interval (seconds) for database backup cron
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
    /// Load settings from a `.env` file, falling back to environment variables.
    pub fn load(path: &str) -> anyhow::Result<Self> {
        // Load .env file if it exists (ignore if not)
        let _ = dotenvy::from_filename(path);

        // Build config from environment
        let mut s = config::Config::builder();

        // Start with defaults
        s = s.set_default("database_url", Self::default().database_url)
            .context("set default database_url")?;
        s = s.set_default("bind_addr", Self::default().bind_addr.to_string())
            .context("set default bind_addr")?;
        s = s.set_default("base_path", Self::default().base_path)
            .context("set default base_path")?;
        s = s.set_default("singbox_bin", Self::default().singbox_bin)
            .context("set default singbox_bin")?;
        s = s.set_default("singbox_config_path", Self::default().singbox_config_path.to_string_lossy().as_ref())
            .context("set default singbox_config_path")?;
        s = s.set_default("singbox_api_addr", Self::default().singbox_api_addr.to_string())
            .context("set default singbox_api_addr")?;
        s = s.set_default("log_level", Self::default().log_level)
            .context("set default log_level")?;
        s = s.set_default("stats_interval_secs", Self::default().stats_interval_secs.to_string())
            .context("set default stats_interval_secs")?;
        s = s.set_default("backup_interval_secs", Self::default().backup_interval_secs.to_string())
            .context("set default backup_interval_secs")?;

        // Override from environment (XUI_* vars)
        s = s.add_source(config::Environment::with_prefix("XUI"));

        let cfg = s.build().context("Failed to build config")?;

        let settings = cfg
            .try_deserialize::<Settings>()
            .context("Failed to deserialize config")?;

        Ok(settings)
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
