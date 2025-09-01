use axum::{http::StatusCode, response::Json};
use serde_json::json;

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
    pub details: String,
}

impl axum::response::IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let body = Json(json!({
            "error": self.message,
            "details": self.details
        }));
        
        (self.status, body).into_response()
    }
}

/// Validate the input prompt
pub fn validate_prompt(prompt: &str) -> ApiResult<()> {
    if prompt.is_empty() || prompt.trim().is_empty() {
        return Err(ApiError {
            status: StatusCode::BAD_REQUEST,
            message: "Invalid input".to_string(),
            details: "Prompt cannot be empty".to_string(),
        });
    }
    
    if prompt.len() > 10000 {
        return Err(ApiError {
            status: StatusCode::PAYLOAD_TOO_LARGE,
            message: "Prompt too long".to_string(),
            details: "Prompt must be less than 10,000 characters".to_string(),
        });
    }
    
    Ok(())
}

/// Validate the max_tokens parameter
pub fn validate_max_tokens(max_tokens: usize, min_val: usize, max_val: usize) -> ApiResult<()> {
    if max_tokens < min_val || max_tokens > max_val {
        return Err(ApiError {
            status: StatusCode::BAD_REQUEST,
            message: "Invalid input".to_string(),
            details: format!("max_tokens must be between {} and {}", min_val, max_val),
        });
    }
    
    Ok(())
}

/// Validate and return model name
pub fn validate_model_name(model_name: Option<&str>) -> ApiResult<String> {
    let model_name = model_name.unwrap_or("tinyllama");
    
    // For this comparison, we only support tinyllama
    if model_name.to_lowercase() != "tinyllama" {
        return Err(ApiError {
            status: StatusCode::BAD_REQUEST,
            message: "Invalid input".to_string(),
            details: "Only 'tinyllama' model is supported".to_string(),
        });
    }
    
    Ok(model_name.to_lowercase())
}