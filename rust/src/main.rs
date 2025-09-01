mod api;
mod config;
mod models;
mod utils;

use api::{generate_text, health_check};
use config::Settings;
use models::LLMHandler;

use axum::{
    routing::{get, post},
    Json, Router,
};
use serde_json::json;
use std::{net::SocketAddr, sync::Arc, time::Instant};
use tokio::sync::Mutex;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tracing::{info, error};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    info!("[STARTUP] Initializing LLM API server...");
    
    // Load settings
    let settings = Arc::new(Settings::default());
    
    // Initialize LLM handler
    let mut llm_handler = LLMHandler::new(settings.clone());
    let success = match llm_handler.load_model().await {
        Ok(success) => success,
        Err(e) => {
            error!("[STARTUP] Model loading error: {}", e);
            false
        }
    };
    
    if !success {
        error!("[STARTUP] Failed to load model - server may not function properly");
    } else {
        info!("[STARTUP] Server initialization complete");
    }
    
    let llm_handler = Arc::new(Mutex::new(llm_handler));
    let start_time = Instant::now();
    
    // Create router
    let app = Router::new()
        .route("/", get(root))
        .route(
            "/generate",
            post(generate_text).with_state(llm_handler.clone())
        )
        .route(
            "/health",
            get(health_check).with_state((llm_handler, start_time))
        )
        .layer(
            ServiceBuilder::new()
                .layer(CorsLayer::new().allow_origin(Any))
        );
    
    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], settings.port));
    info!("[STARTUP] Starting server on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}

async fn root() -> Json<serde_json::Value> {
    Json(json!({
        "service": "LLM Comparison API - Rust",
        "version": "1.0.0",
        "port": 8003,
        "endpoints": ["/generate", "/health"]
    }))
}