use chrono::{DateTime, Utc};
use std::time::{Duration, Instant};

pub struct AppState {
    start_instant: Instant,
    start_time: DateTime<Utc>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            start_instant: Instant::now(),
            start_time: Utc::now(),
        }
    }

    pub fn uptime(&self) -> Duration {
        self.start_instant.elapsed()
    }

    pub fn start_time_iso(&self) -> String {
        self.start_time.to_rfc3339()
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;

    #[test]
    fn test_app_state_tracks_start_time() {
        let state = AppState::new();
        sleep(Duration::from_millis(10));
        let uptime = state.uptime();
        assert!(uptime.as_millis() >= 10);
    }

    #[test]
    fn test_app_state_start_time_iso_format() {
        let state = AppState::new();
        let iso = state.start_time_iso();
        // Should be valid ISO 8601 / RFC 3339 format
        assert!(iso.contains("T"));
        assert!(iso.contains("+") || iso.contains("Z"));
    }
}
