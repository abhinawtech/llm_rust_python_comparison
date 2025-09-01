use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub tokens_generated: usize,
    pub generation_time_ms: u64,
    pub tokens_per_second: f64,
    pub model_used: String,
    pub prompt_tokens: usize,
    pub total_tokens: usize,
}

pub struct MetricsCalculator;

impl MetricsCalculator {
    /// Calculate performance metrics for LLM generation
    pub fn calculate_performance_metrics(
        start_time: f64,
        end_time: f64,
        tokens_generated: usize,
        prompt_tokens: usize,
        model_name: &str,
    ) -> PerformanceMetrics {
        let generation_time_ms = ((end_time - start_time) * 1000.0).round() as u64;
        let tokens_per_second = if (end_time - start_time) > 0.0 {
            ((tokens_generated as f64) / (end_time - start_time) * 100.0).round() / 100.0
        } else {
            0.0
        };
        
        PerformanceMetrics {
            tokens_generated,
            generation_time_ms,
            tokens_per_second,
            model_used: model_name.to_string(),
            prompt_tokens,
            total_tokens: prompt_tokens + tokens_generated,
        }
    }
    
    /// Get current timestamp in ISO 8601 format
    pub fn get_current_timestamp() -> String {
        Utc::now().to_rfc3339()
    }
    
    /// Get current time in seconds (floating point)
    pub fn get_current_time_ms() -> f64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs_f64()
    }
}