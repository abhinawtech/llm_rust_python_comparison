# LLM Comparison API - Rust Axum

Rust implementation of the LLM comparison API using Axum and Candle.

## Setup

1. Build the project:
```bash
cargo build --release
```

2. Run the server:
```bash
cargo run --release
```

The server will start on port 8003.

## API Endpoints

### POST /generate
Generate text using the loaded model.

**Request:**
```json
{
  "prompt": "Hello, how are you?",
  "max_tokens": 100,
  "model_name": "tinyllama"
}
```

**Response:**
```json
{
  "generated_text": "I'm doing well, thank you for asking!",
  "metrics": {
    "tokens_generated": 8,
    "generation_time_ms": 250,
    "tokens_per_second": 32.00,
    "model_used": "tinyllama",
    "prompt_tokens": 6,
    "total_tokens": 14
  },
  "timestamp": "2024-01-01T12:00:00.000Z"
}
```

### GET /health
Health check endpoint.

**Response:**
```json
{
  "status": "healthy",
  "model_loaded": true,
  "uptime_seconds": 3600,
  "version": "1.0.0"
}
```

## Configuration

Edit `src/config.rs` to modify:
- Server host/port
- Model configuration
- Generation parameters

## Features

- High-performance async server using Axum
- Highly optimized CPU inference with zero-overhead abstractions
- Efficient model loading and caching
- Comprehensive error handling and logging