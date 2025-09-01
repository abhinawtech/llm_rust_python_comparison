# LLM Comparison Makefile

.PHONY: help build start stop test clean logs

# Default target
help:
	@echo "LLM Comparison Project"
	@echo "======================"
	@echo ""
	@echo "Available commands:"
	@echo "  build         - Build all Docker containers"
	@echo "  start         - Start all servers with Docker Compose"
	@echo "  stop          - Stop all servers"
	@echo "  benchmark     - Run performance benchmark"
	@echo "  clean         - Clean up containers and images"
	@echo "  logs          - Show logs from all services"
	@echo "  logs-python   - Show Python server logs"
	@echo "  logs-rust     - Show Rust server logs"
	@echo ""
	@echo "Development commands:"
	@echo "  dev-python    - Run Python server locally"
	@echo "  dev-rust      - Run Rust server locally"
	@echo "  install-deps  - Install local dependencies"

# Docker operations
build:
	@echo "🏗 Building all Docker containers..."
	docker-compose build

start:
	@echo "🚀 Starting all LLM API servers..."
	docker-compose up -d
	@echo "✅ All servers started!"
	@echo "   Python:     http://localhost:8001"
	@echo "   Rust:       http://localhost:8003"

stop:
	@echo "🛑 Stopping all servers..."
	docker-compose down

# Logs
logs:
	docker-compose logs -f

logs-python:
	docker-compose logs -f python-api

logs-rust:
	docker-compose logs -f rust-api

# Cleanup
clean:
	@echo "🧹 Cleaning up containers and images..."
	docker-compose down --rmi all --volumes --remove-orphans

# Development
dev-python:
	@echo "🐍 Starting Python server locally..."
	cd python && python3 -m venv venv && source venv/bin/activate && pip install -r requirements.txt
	cd python && source venv/bin/activate && PYTHONPATH=. python src/main.py


dev-rust:
	@echo "🦀 Starting Rust server locally..."
	cd rust && cargo run --release

install-deps:
	@echo "📦 Installing dependencies..."
	cd python && python3 -m venv venv && source venv/bin/activate && pip install -r requirements.txt
	cd rust && cargo fetch

# Health checks
health:
	@echo "🏥 Checking server health..."
	@curl -s http://localhost:8001/health | jq '.' || echo "❌ Python server not responding"
	@curl -s http://localhost:8003/health | jq '.' || echo "❌ Rust server not responding"

# Benchmark
benchmark:
	@echo "📊 Running performance benchmark..."
	@echo "Use curl to test servers manually:"
	@echo "curl -X POST http://localhost:8001/generate -H \"Content-Type: application/json\" -d '{\"prompt\": \"Hello\", \"max_tokens\": 20, \"model_name\": \"tinyllama\"}'"
	@echo "curl -X POST http://localhost:8003/generate -H \"Content-Type: application/json\" -d '{\"prompt\": \"Hello\", \"max_tokens\": 20, \"model_name\": \"tinyllama\"}'"