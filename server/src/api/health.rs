use axum::{Json, extract::State};
use serde::Serialize;
use std::sync::Arc;

use crate::format_duration;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub uptime_seconds: u64,
    pub uptime_human: String,
    pub server_start: String,
}

pub async fn health_handler(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    let uptime = state.uptime();
    Json(HealthResponse {
        status: "healthy".to_string(),
        uptime_seconds: uptime.as_secs(),
        uptime_human: format_duration(uptime),
        server_start: state.start_time_iso(),
    })
}
