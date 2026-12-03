//! Traffic statistics collection from sing-box API.

use anyhow::Result;
use serde::Deserialize;

/// Traffic statistics collected from sing-box.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TrafficStats {
    /// Upload speed (bytes/sec)
    pub up_speed: f64,
    /// Download speed (bytes/sec)
    pub down_speed: f64,
    /// Total upload (bytes)
    pub total_up: u64,
    /// Total download (bytes)
    pub total_down: u64,
    /// Per-user traffic breakdown
    pub users: Vec<UserTraffic>,
}

/// Per-user traffic data.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct UserTraffic {
    pub email: String,
    pub up: u64,
    pub down: u64,
}

/// Collects traffic statistics from sing-box's API endpoint.
pub struct StatsCollector {
    api_addr: String,
}

impl StatsCollector {
    /// Create a new stats collector for the given sing-box API address.
    #[must_use]
    pub fn new(api_addr: &str) -> Self {
        Self {
            api_addr: api_addr.to_string(),
        }
    }

    /// Fetch current traffic statistics from sing-box.
    ///
    /// sing-box exposes stats at `/stats` via its JSON API when
    /// `experimental.clash_api` is enabled in config.
    pub async fn fetch(&self) -> Result<TrafficStats> {
        let url = format!("http://{}/stats", self.api_addr);

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()?;

        let resp = client.get(&url).send().await?;
        let stats: TrafficStats = resp.json().await?;

        Ok(stats)
    }

    /// Fetch traffic for a specific user by email.
    pub async fn fetch_user(&self, email: &str) -> Result<Option<UserTraffic>> {
        let stats = self.fetch().await?;
        Ok(stats.users.into_iter().find(|u| u.email == email))
    }
}
