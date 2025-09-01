use axum::{extract::State, response::Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, error};

use crate::{
    models::LLMHandler,
    utils::{
        validation::{validate_prompt, validate_max_tokens, validate_model_name, ApiResult, ApiError},
        metrics::{MetricsCalculator, PerformanceMetrics},
    },
};

#[derive(Debug, Deserialize)]
pub struct GenerateRequest {
    pub prompt: String,
    pub max_tokens: usize,
    pub model_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GenerateResponse {
    pub generated_text: String,
    pub metrics: PerformanceMetrics,
    pub timestamp: String,
}

pub async fn generate_text(
    State(llm_handler): State<Arc<Mutex<LLMHandler>>>,
    Json(request): Json<GenerateRequest>,
) -> ApiResult<Json<GenerateResponse>> {
    // Validate input
    validate_prompt(&request.prompt)?;
    validate_max_tokens(request.max_tokens, 1, 2048)?;
    let model_name = validate_model_name(request.model_name.as_deref())?;
    
    // Get handler and check if model is loaded
    let mut handler = llm_handler.lock().await;
    
    if !handler.is_loaded() {
        return Err(ApiError {
            status: axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            message: "Generation failed".to_string(),
            details: "Model not loaded".to_string(),
        });
    }
    
    // Log request
    let prompt_tokens = handler.count_tokens(&request.prompt);
    info!(
        "[API] Request received: prompt_length={}, max_tokens={}",
        request.prompt.len(),
        request.max_tokens
    );
    
    // Record start time
    let start_time = MetricsCalculator::get_current_time_ms();
    
    // Generate text
    let generated_text = match handler.generate(&request.prompt, request.max_tokens).await {
        Ok(text) => text,
        Err(e) => {
            error!("[GENERATION] Generation failed: {}", e);
            return Err(ApiError {
                status: axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                message: "Generation failed".to_string(),
                details: e.to_string(),
            });
        }
    };
    
    // Calculate metrics
    let end_time = MetricsCalculator::get_current_time_ms();
    let tokens_generated = handler.count_tokens(&generated_text);
    
    let metrics = MetricsCalculator::calculate_performance_metrics(
        start_time,
        end_time,
        tokens_generated,
        prompt_tokens,
        &model_name,
    );
    
    // Log metrics
    info!(
        "[METRICS] Generated {} tokens in {}ms ({} tok/s)",
        tokens_generated,
        metrics.generation_time_ms,
        metrics.tokens_per_second
    );
    
    Ok(Json(GenerateResponse {
        generated_text,
        metrics,
        timestamp: MetricsCalculator::get_current_timestamp(),
    }))
}