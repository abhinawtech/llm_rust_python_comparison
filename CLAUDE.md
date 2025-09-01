# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is an LLM performance comparison project that implements three identical TinyLlama-1.1B-Chat-v1.0 API servers in Python, and Rust to enable fair performance benchmarking. All implementations use the same model, chat template, and generation parameters to ensure identical behavior.

## Development Commands

### Docker (Recommended)
```bash
# Start all servers
make start
# or
docker-compose up --build

# Stop servers
make stop

# View logs
make logs
```

### Local Development
```bash
# Python server (port 8001)
cd python && pip install -r requirements.txt
cd python/src && python main.py

# Rust server (port 8003)  
cd rust && cargo run --release
```

### Testing
```bash
# Run comprehensive comparison tests
python test_comparison.py --output results.json

# Quick validation test
python quick_comparison_test.py

# Validate all implementations
python validate_implementations.py

# Health check all servers
make health
```

### Build Commands
```bash
# Build all Docker containers
make build

# Install local dependencies
make install-deps
```

## Architecture

### Multi-Language Implementation
- **Python** (FastAPI + Transformers): Port 8001, production-ready async API
- **Rust** (Axum + Candle): Port 8003, high-performance native ML inference

### Key Components

#### Python Implementation (`python/`)
- `src/main.py`: FastAPI application with lifespan management
- `src/models/llm_handler.py`: HuggingFace Transformers integration
- `config/settings.py`: Configuration management
- Uses `TinyLlama/TinyLlama-1.1B-Chat-v1.0` with PyTorch backend

#### Rust Implementation (`rust/`)
- `src/main.rs`: Axum server with async request handling
- `src/models/tinyllama.rs`: Native Candle ML implementation
- `src/config.rs`: Settings and configuration
- Features optimized CPU inference with memory-efficient tensor operations

### API Specification
All implementations expose identical REST APIs:
- `POST /generate`: Text generation with metrics
- `GET /health`: Health check with model status
- `GET /`: Service information

### Chat Template
All implementations use identical formatting:
```
Input: "Hello, how are you?"
Template: "User: Hello, how are you?\nAssistant:"
```

### Generation Parameters (Identical Across All)
- Temperature: 0.8
- Top-K: 50
- Max tokens: 1-2048 (user configurable)
- Model: TinyLlama/TinyLlama-1.1B-Chat-v1.0

## Testing Framework

The repository includes comprehensive test suites:
- `test_comparison.py`: Main comparison test suite with concurrent testing
- `quick_comparison_test.py`: Fast validation tests
- `validate_implementations.py`: Implementation consistency checker

### Running Performance Comparisons
```bash
# Test specific servers
python test_comparison.py --servers python rust

# Save detailed results
python test_comparison.py --output benchmark_results.json

# Benchmark mode
make benchmark
```

## Model Configuration

All implementations use the official TinyLlama-1.1B-Chat-v1.0 model with:
- 1.1B parameters, 22 layers, 2048 context length
- Consistent tokenization and generation parameters
- Automatic model downloading and caching
- Identical chat template formatting

## Development Notes

### Code Consistency
- All implementations maintain identical API contracts
- Response structures are byte-identical for same inputs
- Error handling follows consistent HTTP status codes
- Metrics calculation uses same logic across languages

### Performance Expectations
- Python: 8-12 tok/s, ~3GB memory
- Rust: 10-14 tok/s, ~2.2GB memory, fastest startup

### Docker Deployment
Each implementation includes optimized Dockerfiles with:
- Multi-stage builds
- Health checks every 30s
- Resource limits and volume mounts for model caching