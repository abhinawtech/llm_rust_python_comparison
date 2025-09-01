import time
from typing import Dict, Any
from datetime import datetime, timezone

class MetricsCalculator:
    @staticmethod
    def calculate_performance_metrics(
        start_time: float,
        end_time: float,
        tokens_generated: int,
        prompt_tokens: int,
        model_name: str
    ) -> Dict[str, Any]:
        """Calculate performance metrics for LLM generation."""
        generation_time_ms = int((end_time - start_time) * 1000)
        tokens_per_second = round(tokens_generated / ((end_time - start_time)), 2) if (end_time - start_time) > 0 else 0.0
        
        return {
            "tokens_generated": tokens_generated,
            "generation_time_ms": generation_time_ms,
            "tokens_per_second": tokens_per_second,
            "model_used": model_name,
            "prompt_tokens": prompt_tokens,
            "total_tokens": prompt_tokens + tokens_generated
        }
    
    @staticmethod
    def get_current_timestamp() -> str:
        """Get current timestamp in ISO 8601 format."""
        return datetime.now(timezone.utc).isoformat()
    
    @staticmethod
    def get_current_time_ms() -> float:
        """Get current time in milliseconds."""
        return time.time()