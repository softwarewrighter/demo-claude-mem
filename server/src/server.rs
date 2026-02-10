use axum::{Router, routing::get};
use std::sync::Arc;
use tower_http::services::ServeDir;

use crate::api::health::health_handler;
use crate::state::AppState;

pub fn create_router(state: Arc<AppState>, static_dir: &str) -> Router {
    let serve_dir = ServeDir::new(static_dir)
        .precompressed_gzip()
        .not_found_service(ServeDir::new(static_dir).append_index_html_on_directories(true));

    Router::new()
        .route("/api/health", get(health_handler))
        .fallback_service(serve_dir)
        .with_state(state)
}

pub fn create_router_without_static(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/health", get(health_handler))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;

    #[tokio::test]
    async fn test_health_endpoint_returns_200() {
        let state = Arc::new(AppState::new());
        let app = create_router_without_static(state);
        let server = TestServer::new(app).unwrap();

        let response = server.get("/api/health").await;
        response.assert_status_ok();
    }

    #[tokio::test]
    async fn test_health_endpoint_returns_json() {
        let state = Arc::new(AppState::new());
        let app = create_router_without_static(state);
        let server = TestServer::new(app).unwrap();

        let response = server.get("/api/health").await;
        let json: serde_json::Value = response.json();

        assert_eq!(json["status"], "healthy");
        assert!(json["uptime_seconds"].is_number());
        assert!(json["uptime_human"].is_string());
        assert!(json["server_start"].is_string());
    }
}
