use axum::{extract::State, response::Json};
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::models::LLMHandler;

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub model_loaded: bool,
    pub uptime_seconds: u64,
    pub version: String,
}

pub async fn health_check(
    State((llm_handler, start_time)): State<(Arc<Mutex<LLMHandler>>, std::time::Instant)>,
) -> Json<HealthResponse> {
    let handler = llm_handler.lock().await;
    let uptime_seconds = start_time.elapsed().as_secs();
    
    Json(HealthResponse {
        status: if handler.is_loaded() {
            "healthy".to_string()
        } else {
            "unhealthy".to_string()
        },
        model_loaded: handler.is_loaded(),
        uptime_seconds,
        version: "1.0.0".to_string(),
    })
}