# Bedrock Platform Makefile
# Provides common commands for building, testing, and deploying the platform

.PHONY: help build test clean install dev docker

# Default target
help:
	@echo "Bedrock Platform - Available commands:"
	@echo ""
	@echo "Build commands:"
	@echo "  build-rust      Build Rust core library"
	@echo "  build-python    Build Python bindings"
	@echo "  build-ui        Build TypeScript UI"
	@echo "  build-all       Build all components"
	@echo ""
	@echo "Test commands:"
	@echo "  test-rust       Run Rust tests"
	@echo "  test-python     Run Python tests"
	@echo "  test-ui         Run UI tests"
	@echo "  test-all        Run all tests"
	@echo "  test-coverage   Run tests with coverage"
	@echo ""
	@echo "Development commands:"
	@echo "  dev-rust        Start Rust development server"
	@echo "  dev-python      Start Python development mode"
	@echo "  dev-ui          Start UI development server"
	@echo "  dev-all         Start all development servers"
	@echo ""
	@echo "Installation commands:"
	@echo "  install-rust    Install Rust dependencies"
	@echo "  install-python  Install Python dependencies"
	@echo "  install-ui      Install UI dependencies"
	@echo "  install-all     Install all dependencies"
	@echo ""
	@echo "Deployment commands:"
	@echo "  docker-build    Build Docker image"
	@echo "  docker-run      Run Docker container"
	@echo "  package-python  Package Python wheel"
	@echo "  package-ui      Package UI for production"
	@echo "  package-all     Package all components"
	@echo ""
	@echo "Utility commands:"
	@echo "  clean           Clean build artifacts"
	@echo "  format          Format all code"
	@echo "  lint            Lint all code"
	@echo "  docs            Generate documentation"

# Build commands
build-rust:
	@echo "Building Rust core..."
	cd core && cargo build --release

build-python:
	@echo "Building Python bindings..."
	cd python && maturin build --release

build-ui:
	@echo "Building TypeScript UI..."
	cd ui && npm run build

build-all: build-rust build-python build-ui
	@echo "All components built successfully!"

# Test commands
test-rust:
	@echo "Running Rust tests..."
	cd core && cargo test

test-python:
	@echo "Running Python tests..."
	cd python && python -m pytest tests/ -v --cov=src

test-ui:
	@echo "Running UI tests..."
	cd ui && npm run test

test-all: test-rust test-python test-ui
	@echo "All tests completed!"

test-coverage: test-rust test-python test-ui
	@echo "Generating coverage reports..."
	cd core && cargo test --all-features --no-fail-fast -- --nocapture
	cd python && python -m pytest tests/ -v --cov=src --cov-report=html
	cd ui && npm run test:coverage

# Development commands
dev-rust:
	@echo "Starting Rust development..."
	cd core && cargo watch -x test

dev-python:
	@echo "Starting Python development mode..."
	cd python && maturin develop && python -m pytest tests/ -f

dev-ui:
	@echo "Starting UI development server..."
	cd ui && npm run dev

dev-all:
	@echo "Starting all development servers..."
	@echo "UI server: http://localhost:5173"
	@echo "Use 'make dev-ui', 'make dev-python', or 'make dev-rust' for individual servers"

# Installation commands
install-rust:
	@echo "Installing Rust dependencies..."
	cd core && cargo fetch

install-python:
	@echo "Installing Python dependencies..."
	cd python && pip install -e ".[dev]"

install-ui:
	@echo "Installing UI dependencies..."
	cd ui && npm install

install-all: install-rust install-python install-ui
	@echo "All dependencies installed!"

# Deployment commands
docker-build:
	@echo "Building Docker image..."
	docker build -t bedrock:latest .

docker-run:
	@echo "Running Docker container..."
	docker run -p 5173:5173 -p 8000:8000 bedrock:latest

package-python:
	@echo "Packaging Python wheel..."
	cd python && maturin build --release --out dist

package-ui:
	@echo "Packaging UI for production..."
	cd ui && npm run build
	cd ui && tar -czf bedrock-ui.tar.gz dist/

package-all: package-python package-ui
	@echo "All components packaged!"

# Utility commands
clean:
	@echo "Cleaning build artifacts..."
	cd core && cargo clean
	cd python && rm -rf build/ dist/ *.egg-info/
	cd ui && rm -rf dist/ node_modules/.cache/
	@echo "Clean completed!"

format:
	@echo "Formatting all code..."
	cd core && cargo fmt
	cd python && black src/ tests/
	cd ui && npm run format || echo "No format script defined"
	@echo "Code formatted!"

lint:
	@echo "Linting all code..."
	cd core && cargo clippy -- -D warnings
	cd python && ruff check src/ tests/
	cd ui && npm run lint || echo "No lint script defined"
	@echo "Linting completed!"

docs:
	@echo "Generating documentation..."
	cd core && cargo doc --no-deps --open
	cd python && mkdocs build
	cd ui && npm run docs || echo "No docs script defined"
	@echo "Documentation generated!"

# Environment setup
setup-dev:
	@echo "Setting up development environment..."
	make install-all
	@echo "Development environment ready!"
	@echo "Run 'make dev-all' to start development servers"

# CI/CD helpers
ci-test:
	@echo "Running CI tests..."
	make test-all

ci-build:
	@echo "Running CI build..."
	make build-all

ci-package:
	@echo "Running CI packaging..."
	make package-all

# Quick start commands
quickstart:
	@echo "Quick start - building and running bedrock..."
	make install-all
	make build-all
	make dev-ui

# Version management
version:
	@echo "Bedrock Platform Version:"
	@cd core && cargo package --no-default-features --dry-run | grep "version"
	@cd python && python -c "import sys; print(f'Python {sys.version}')"
	@cd ui && node --version && npm --version
