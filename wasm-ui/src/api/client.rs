use gloo_net::http::Request;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
pub struct HealthData {
    pub status: String,
    pub uptime_seconds: u64,
    pub uptime_human: String,
    pub server_start: String,
}

impl HealthData {
    pub fn loading() -> Self {
        Self {
            status: "loading...".to_string(),
            uptime_seconds: 0,
            uptime_human: "...".to_string(),
            server_start: "...".to_string(),
        }
    }

    pub fn error(msg: &str) -> Self {
        Self {
            status: format!("error: {}", msg),
            uptime_seconds: 0,
            uptime_human: "N/A".to_string(),
            server_start: "N/A".to_string(),
        }
    }
}

pub async fn fetch_health() -> Result<HealthData, String> {
    Request::get("/api/health")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<HealthData>()
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_data_default() {
        let data = HealthData::default();
        assert_eq!(data.status, "");
        assert_eq!(data.uptime_seconds, 0);
    }

    #[test]
    fn test_health_data_loading() {
        let data = HealthData::loading();
        assert_eq!(data.status, "loading...");
    }

    #[test]
    fn test_health_data_error() {
        let data = HealthData::error("connection failed");
        assert!(data.status.contains("error"));
        assert!(data.status.contains("connection failed"));
    }
}
