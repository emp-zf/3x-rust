//! sing-box process supervision — start, stop, restart, health check.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tracing::{error, info, warn};

/// Manages the sing-box child process lifecycle.
pub struct SingBoxSupervisor {
    /// Path to the sing-box binary
    bin_path: PathBuf,
    /// Path to the config directory
    config_path: PathBuf,
    /// sing-box API address for stats queries
    api_addr: SocketAddr,

    /// Handle to the running child process
    child: Arc<Mutex<Option<Child>>>,
    /// Whether the supervisor is shutting down
    stopping: Arc<AtomicBool>,
}

impl SingBoxSupervisor {
    /// Create a new sing-box supervisor.
    #[must_use]
    pub fn new(bin_path: &str, config_path: &PathBuf, api_addr: SocketAddr) -> Self {
        Self {
            bin_path: PathBuf::from(bin_path),
            config_path: config_path.clone(),
            api_addr,
            child: Arc::new(Mutex::new(None)),
            stopping: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Start the sing-box process.
    pub async fn start(&self) -> Result<()> {
        let config_file = self.config_path.join("config.json");
        if !config_file.exists() {
            warn!("sing-box config not found at {:?}, creating default", config_file);
            // Create directory if needed
            tokio::fs::create_dir_all(&self.config_path).await?;
            // Write minimal config
            let default_config = serde_json::json!({
                "log": {
                    "level": "info",
                    "output": self.config_path.join("sing-box.log")
                },
                "inbounds": [],
                "outbounds": [
                    {"type": "direct", "tag": "direct"},
                    {"type": "block", "tag": "block"}
                ],
                "route": {
                    "rules": [],
                    "final": "direct"
                }
            });
            let config_str = serde_json::to_string_pretty(&default_config)?;
            tokio::fs::write(&config_file, config_str).await?;
            info!("Created default sing-box config at {:?}", config_file);
        }

        let mut child = Command::new(&self.bin_path)
            .arg("run")
            .arg("-c")
            .arg(&config_file)
            .arg("-D")
            .arg(&self.config_path)
            .kill_on_drop(true)
            .spawn()
            .context("Failed to start sing-box")?;

        info!("sing-box started (PID: {})", child.id().unwrap_or(0));

        let mut child_handle = self.child.lock().await;
        *child_handle = Some(child);

        Ok(())
    }

    /// Gracefully stop the sing-box process.
    pub async fn stop(&self) -> Result<()> {
        self.stopping.store(true, Ordering::SeqCst);

        let mut child_handle = self.child.lock().await;
        if let Some(ref mut child) = *child_handle {
            info!("Stopping sing-box (PID: {})", child.id().unwrap_or(0));
            child.kill().await.context("Failed to kill sing-box")?;
            child.wait().await.context("Failed to wait for sing-box")?;
            info!("sing-box stopped");
        }

        Ok(())
    }

    /// Reload sing-box config (SIGHUP).
    pub async fn reload(&self) -> Result<()> {
        let child_handle = self.child.lock().await;
        if let Some(ref child) = *child_handle {
            if let Some(pid) = child.id() {
                // Send SIGHUP to reload config
                #[cfg(unix)]
                {
                    use nix::sys::signal::{kill, Signal};
                    use nix::unistd::Pid;
                    kill(Pid::from_raw(pid as i32), Signal::SIGHUP)
                        .context("Failed to send SIGHUP to sing-box")?;
                    info!("Sent SIGHUP to sing-box (PID: {pid})");
                }
                #[cfg(not(unix))]
                {
                    let _ = pid;
                    warn!("SIGHUP not supported on this platform, restarting instead");
                    drop(child_handle);
                    self.stop().await?;
                    self.start().await?;
                }
            }
        }
        Ok(())
    }

    /// Check if sing-box is running.
    pub async fn is_running(&self) -> bool {
        let child_handle = self.child.lock().await;
        if let Some(ref child) = *child_handle {
            child.id().is_some()
        } else {
            false
        }
    }

    /// Get the API address for stats queries.
    #[must_use]
    pub fn api_addr(&self) -> SocketAddr {
        self.api_addr
    }

    /// Get the config path.
    #[must_use]
    pub fn config_path(&self) -> &PathBuf {
        &self.config_path
    }
}

impl Clone for SingBoxSupervisor {
    fn clone(&self) -> Self {
        Self {
            bin_path: self.bin_path.clone(),
            config_path: self.config_path.clone(),
            api_addr: self.api_addr,
            child: self.child.clone(),
            stopping: self.stopping.clone(),
        }
    }
}
