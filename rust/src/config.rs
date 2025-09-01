use std::env;

#[derive(Debug, Clone)]
pub struct Settings {
    // Server Configuration
    #[allow(dead_code)]
    pub host: String,
    pub port: u16,
    
    // Model Configuration
    #[allow(dead_code)]
    pub default_model: String,
    #[allow(dead_code)]
    pub model_name: String,
    #[allow(dead_code)]
    pub model_cache_dir: String,
    
    // Generation Configuration
    #[allow(dead_code)]
    pub max_tokens_limit: usize,
    #[allow(dead_code)]
    pub default_max_tokens: usize,
    
    // Health Check
    pub health_check_prompt: String,
    pub health_check_max_tokens: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8003".to_string())
                .parse()
                .unwrap_or(8003),
            default_model: "tinyllama".to_string(),
            model_name: "TinyLlama/TinyLlama-1.1B-Chat-v1.0".to_string(),
            model_cache_dir: env::var("MODEL_CACHE_DIR")
                .unwrap_or_else(|_| "./models".to_string()),
            max_tokens_limit: 2048,
            default_max_tokens: 100,
            health_check_prompt: "Hello, how are you?".to_string(),
            health_check_max_tokens: 5,
        }
    }
}