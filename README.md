# LLM Comparison Project

This project implements two identical LLM API servers using **TinyLlama-1.1B-Chat-v1.0** in different languages to enable fair performance comparison:

- **Python** (FastAPI + Transformers) - Port 8001
- **Rust** (Axum + Candle) - Port 8003

Both implementations use the official **TinyLlama/TinyLlama-1.1B-Chat-v1.0** model with identical chat template formatting: `User: {prompt}\nAssistant:`

## 🎯 Project Goals

- **Identical Behavior**: Both APIs return byte-identical responses for the same inputs
- **Fair Comparison**: Consistent logic, response format, and error handling across implementations
- **Performance Analysis**: Measure and compare response times, tokens/second, and resource usage
- **Production Ready**: Docker containers, health checks, comprehensive logging

## 🚀 Quick Start

### Option 1: Docker Compose (Recommended)
```bash
# Start all servers
docker-compose up --build

# Test servers manually with curl
```

### Option 2: Run Individually

#### Python Server
```bash
cd python
pip install -r requirements.txt
cd src && python main.py
```

#### Rust Server
```bash
cd rust
cargo run --release
```

## 📋 API Specification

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

## 🧪 Testing

The project includes comprehensive test suites to validate identical behavior:

### Manual Testing
```bash
# Test Python server
curl -X POST http://localhost:8001/generate -H "Content-Type: application/json" -d '{"prompt": "Hello", "max_tokens": 20, "model_name": "tinyllama"}'

# Test Rust server  
curl -X POST http://localhost:8003/generate -H "Content-Type: application/json" -d '{"prompt": "Hello", "max_tokens": 20, "model_name": "tinyllama"}'
```

### Server Features
- Response structure validation
- Performance metrics comparison
- Error handling consistency
- Health check validation
- Concurrent request handling

## 📊 Performance Comparison

The test suites measure and compare:

- **Response Time**: Total API response time
- **Generation Time**: Model inference time  
- **Tokens/Second**: Generation throughput
- **Memory Usage**: RAM consumption
- **CPU Usage**: Processing efficiency

## 🏗 Architecture

### Common Design Patterns
- **Request Validation**: Identical input validation across all implementations
- **Error Handling**: Consistent HTTP status codes and error messages
- **Metrics Collection**: Standardized performance measurement
- **Health Checks**: Uniform health endpoint behavior
- **Logging Format**: Consistent log structure and levels

### Language-Specific Implementations

#### Python (FastAPI)
- **Framework**: FastAPI with Uvicorn
- **ML Library**: Transformers + PyTorch
- **Key Features**: Type hints, async/await, Pydantic validation

#### Rust (Axum)
- **Framework**: Axum + Tokio
- **ML Library**: Candle (native Rust ML)
- **Key Features**: Zero-cost abstractions, memory safety, high performance

## 🐳 Docker Deployment

Each implementation includes:
- Multi-stage Docker builds
- Health checks
- Resource limits
- Volume mounts for model caching

```bash
# Build and run specific server
docker build -f python/docker/Dockerfile -t llm-python python/
docker run -p 8001:8001 llm-python

# Run all servers with networking
docker-compose up --scale python-api=1 --scale rust-api=1
```

## 🔧 Configuration

Each server can be configured via:
- Environment variables
- Configuration files  
- Command line arguments

Common settings:
- `HOST`: Server bind address (default: 0.0.0.0)
- `PORT`: Server port (8001/8002/8003)
- `MODEL_CACHE_DIR`: Model storage location
- `LOG_LEVEL`: Logging verbosity

## 🤝 Contributing

1. Ensure all three implementations maintain identical behavior
2. Add tests for any new features
3. Update all README files consistently
4. Verify Docker builds work correctly

## 📝 License

This project is designed for educational and benchmarking purposes. Please ensure compliance with model licenses when using in production.