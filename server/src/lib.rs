pub mod api;
pub mod server;
pub mod state;

use std::time::Duration;

/// Format a Duration into a human-readable string like "1h 2m 5s"
pub fn format_duration(duration: Duration) -> String {
    let total_secs = duration.as_secs();
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;

    let mut parts = Vec::new();
    if hours > 0 {
        parts.push(format!("{}h", hours));
    }
    if minutes > 0 {
        parts.push(format!("{}m", minutes));
    }
    if seconds > 0 || parts.is_empty() {
        parts.push(format!("{}s", seconds));
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_duration_seconds_only() {
        let duration = Duration::from_secs(45);
        assert_eq!(format_duration(duration), "45s");
    }

    #[test]
    fn test_format_duration_minutes_and_seconds() {
        let duration = Duration::from_secs(125); // 2m 5s
        assert_eq!(format_duration(duration), "2m 5s");
    }

    #[test]
    fn test_format_duration_hours_minutes_seconds() {
        let duration = Duration::from_secs(3725); // 1h 2m 5s
        assert_eq!(format_duration(duration), "1h 2m 5s");
    }

    #[test]
    fn test_format_duration_zero() {
        let duration = Duration::from_secs(0);
        assert_eq!(format_duration(duration), "0s");
    }

    #[test]
    fn test_format_duration_exact_hour() {
        let duration = Duration::from_secs(3600);
        assert_eq!(format_duration(duration), "1h");
    }

    #[test]
    fn test_format_duration_exact_minute() {
        let duration = Duration::from_secs(60);
        assert_eq!(format_duration(duration), "1m");
    }
}
