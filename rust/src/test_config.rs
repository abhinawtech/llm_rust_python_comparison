
        use std::sync::Arc;
        
        mod config;
        mod models;
        
        #[tokio::main]
        async fn main() -> Result<(), Box<dyn std::error::Error>> {
            let settings = Arc::new(config::Settings::default());
            let handler = models::LLMHandler::new(settings.clone());
            
            let test_text = "Hello, how are you?";
            let tokens = handler.count_tokens(test_text);
            let formatted_prompt = format!("User: {}\nAssistant:", test_text);
            let formatted_tokens = handler.count_tokens(&formatted_prompt);
            
            println!("{{");
            println!("  \"model\": \"{}\",", settings.model_name);
            println!("  \"port\": {},", settings.port);
            println!("  \"tokens\": {},", tokens);
            println!("  \"formatted_tokens\": {},", formatted_tokens);
            println!("  \"template\": \"{}\"", formatted_prompt);
            println!("}}");
            
            Ok(())
        }
        