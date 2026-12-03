use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};

/// Simple in-memory rate limiter for login endpoints.
/// Tracks attempts per IP; blocks after configurable threshold.
pub struct LoginRateLimiter {
    attempts: Mutex<HashMap<String, Vec<Instant>>>,
    max_attempts: usize,
    window: Duration,
}

impl LoginRateLimiter {
    #[must_use]
    pub fn new(max_attempts: usize, window_secs: u64) -> Self {
        Self {
            attempts: Mutex::new(HashMap::new()),
            max_attempts,
            window: Duration::from_secs(window_secs),
        }
    }

    /// Check if an IP is rate-limited.
    pub fn is_limited(&self, ip: &str) -> bool {
        let mut attempts = self.attempts.lock().unwrap();
        let now = Instant::now();

        // Prune expired entries
        let entries = attempts.entry(ip.to_string()).or_default();
        entries.retain(|t| now.duration_since(*t) < self.window);

        if entries.len() >= self.max_attempts {
            return true;
        }

        entries.push(now);
        false
    }
}

/// Rate limiting middleware for login routes.
pub async fn rate_limit(req: Request, next: Next) -> Result<Response, StatusCode> {
    // TODO: Extract IP from request and check rate limiter
    Ok(next.run(req).await)
}
