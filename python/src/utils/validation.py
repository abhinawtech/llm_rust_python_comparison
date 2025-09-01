from fastapi import HTTPException
from typing import Optional

def validate_prompt(prompt: str) -> None:
    """Validate the input prompt."""
    if not prompt or not prompt.strip():
        raise HTTPException(status_code=400, detail={"error": "Invalid input", "details": "Prompt cannot be empty"})
    
    if len(prompt) > 10000:  # Reasonable limit
        raise HTTPException(status_code=413, detail={"error": "Prompt too long", "details": "Prompt must be less than 10,000 characters"})

def validate_max_tokens(max_tokens: int, min_val: int = 1, max_val: int = 2048) -> None:
    """Validate the max_tokens parameter."""
    if max_tokens < min_val or max_tokens > max_val:
        raise HTTPException(
            status_code=400, 
            detail={"error": "Invalid input", "details": f"max_tokens must be between {min_val} and {max_val}"}
        )

def validate_model_name(model_name: Optional[str]) -> str:
    """Validate and return model name."""
    if model_name is None:
        return "tinyllama"
    
    # For this comparison, we only support tinyllama
    if model_name.lower() not in ["tinyllama"]:
        raise HTTPException(
            status_code=400,
            detail={"error": "Invalid input", "details": "Only 'tinyllama' model is supported"}
        )
    
    return model_name.lower()