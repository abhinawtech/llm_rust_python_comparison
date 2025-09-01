import os
from typing import Optional

class Settings:
    # Server Configuration
    HOST: str = "0.0.0.0"
    PORT: int = 8001
    
    # Model Configuration
    DEFAULT_MODEL: str = "tinyllama"
    MODEL_NAME: str = "TinyLlama/TinyLlama-1.1B-Chat-v1.0"  # Official TinyLlama Chat model
    MODEL_CACHE_DIR: str = os.getenv("MODEL_CACHE_DIR", "./models")
    
    # Generation Configuration
    MAX_TOKENS_LIMIT: int = 2048
    DEFAULT_MAX_TOKENS: int = 100
    
    # Logging Configuration
    LOG_LEVEL: str = os.getenv("LOG_LEVEL", "INFO")
    
    # Health Check
    HEALTH_CHECK_PROMPT: str = "Hello, how are you?"
    HEALTH_CHECK_MAX_TOKENS: int = 5

settings = Settings()