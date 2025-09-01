import logging
import sys
from contextlib import asynccontextmanager
from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel, Field
from typing import Optional, Dict, Any
import uvicorn

# Import our modules
from config.settings import settings
from src.models.llm_handler import LLMHandler
from src.utils.validation import validate_prompt, validate_max_tokens, validate_model_name
from src.utils.metrics import MetricsCalculator

# Configure logging
logging.basicConfig(
    level=getattr(logging, settings.LOG_LEVEL),
    format="[%(asctime)s] [%(levelname)s] [%(name)s] %(message)s",
    datefmt="%Y-%m-%dT%H:%M:%SZ"
)
logger = logging.getLogger(__name__)

# Global LLM handler
llm_handler: Optional[LLMHandler] = None

# Request/Response models
class GenerateRequest(BaseModel):
    prompt: str = Field(..., description="The input prompt for text generation")
    max_tokens: int = Field(..., ge=1, le=2048, description="Maximum number of tokens to generate")
    model_name: Optional[str] = Field(default="tinyllama", description="Model to use for generation")

class GenerateResponse(BaseModel):
    generated_text: str
    metrics: Dict[str, Any]
    timestamp: str

class HealthResponse(BaseModel):
    status: str
    model_loaded: bool
    uptime_seconds: int
    version: str

class ErrorResponse(BaseModel):
    error: str
    details: str

# Application lifespan management
@asynccontextmanager
async def lifespan(app: FastAPI):
    # Startup
    global llm_handler
    logger.info("[STARTUP] Initializing LLM API server...")
    
    llm_handler = LLMHandler()
    success = await llm_handler.load_model()
    
    if not success:
        logger.error("[STARTUP] Failed to load model - server may not function properly")
    else:
        logger.info("[STARTUP] Server initialization complete")
    
    yield
    
    # Shutdown
    logger.info("[SHUTDOWN] Shutting down server...")

# Create FastAPI app
app = FastAPI(
    title="LLM Comparison API - Python",
    description="Python FastAPI implementation for LLM performance comparison",
    version="1.0.0",
    lifespan=lifespan
)

# Add CORS middleware
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

@app.post("/generate", response_model=GenerateResponse, responses={
    400: {"model": ErrorResponse},
    413: {"model": ErrorResponse},
    500: {"model": ErrorResponse}
})
async def generate_text(request: GenerateRequest):
    """Generate text using the loaded LLM model."""
    try:
        # Validate input
        validate_prompt(request.prompt)
        validate_max_tokens(request.max_tokens, 1, 2048)
        model_name = validate_model_name(request.model_name)
        
        # Check if model is loaded
        if not llm_handler or not llm_handler.model_loaded:
            raise HTTPException(
                status_code=500,
                detail={"error": "Generation failed", "details": "Model not loaded"}
            )
        
        # Log request
        prompt_tokens = llm_handler.count_tokens(request.prompt)
        logger.info(f"[API] Request received: prompt_length={len(request.prompt)}, max_tokens={request.max_tokens}")
        
        # Record start time
        start_time = MetricsCalculator.get_current_time_ms()
        
        # Generate text
        try:
            generated_text = await llm_handler.generate(request.prompt, request.max_tokens)
        except Exception as e:
            raise HTTPException(
                status_code=500,
                detail={"error": "Generation failed", "details": str(e)}
            )
        
        # Calculate metrics
        end_time = MetricsCalculator.get_current_time_ms()
        tokens_generated = llm_handler.count_tokens(generated_text)
        
        metrics = MetricsCalculator.calculate_performance_metrics(
            start_time, end_time, tokens_generated, prompt_tokens, model_name
        )
        
        # Log metrics
        logger.info(f"[METRICS] Generated {tokens_generated} tokens in {metrics['generation_time_ms']}ms ({metrics['tokens_per_second']} tok/s)")
        
        return GenerateResponse(
            generated_text=generated_text,
            metrics=metrics,
            timestamp=MetricsCalculator.get_current_timestamp()
        )
        
    except HTTPException:
        raise
    except Exception as e:
        logger.error(f"[API] Unexpected error: {e}")
        raise HTTPException(
            status_code=500,
            detail={"error": "Generation failed", "details": "Internal server error"}
        )

@app.get("/health", response_model=HealthResponse)
async def health_check():
    """Health check endpoint."""
    import time
    
    uptime = int(time.time() - getattr(health_check, '_start_time', time.time()))
    if not hasattr(health_check, '_start_time'):
        health_check._start_time = time.time()
    
    return HealthResponse(
        status="healthy" if (llm_handler and llm_handler.model_loaded) else "unhealthy",
        model_loaded=bool(llm_handler and llm_handler.model_loaded),
        uptime_seconds=uptime,
        version="1.0.0"
    )

@app.get("/")
async def root():
    """Root endpoint."""
    return {
        "service": "LLM Comparison API - Python",
        "version": "1.0.0",
        "port": settings.PORT,
        "endpoints": ["/generate", "/health"]
    }

if __name__ == "__main__":
    logger.info(f"[STARTUP] Starting server on {settings.HOST}:{settings.PORT}")
    uvicorn.run(
        "main:app",
        host=settings.HOST,
        port=settings.PORT,
        log_level=settings.LOG_LEVEL.lower(),
        reload=False
    )