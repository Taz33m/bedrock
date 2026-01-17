# Bedrock Platform Dockerfile
# Multi-stage build for production deployment

# Stage 1: Build Rust core
FROM rust:1.75-slim as rust-builder
WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy Rust source
COPY core/ /app/core/
COPY python/ /app/python/

# Build Rust core with Python bindings
WORKDIR /app/core
RUN cargo build --release --features python

# Stage 2: Build Python package
FROM python:3.11-slim as python-builder
WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Install maturin
RUN pip install maturin

# Copy Rust build artifacts
COPY --from=rust-builder /app/core/target/release/ /app/core/target/release/
COPY core/ /app/core/
COPY python/ /app/python/

# Build Python wheel
WORKDIR /app/python
RUN maturin build --release --out dist

# Stage 3: Build UI
FROM node:18-slim as ui-builder
WORKDIR /app

# Copy UI source
COPY ui/ /app/ui/

# Build UI
WORKDIR /app/ui
RUN npm ci && npm run build

# Stage 4: Production runtime
FROM python:3.11-slim
WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Copy Python package
COPY --from=python-builder /app/python/dist/ /app/python/dist/
COPY python/ /app/python/

# Install bedrock package
RUN pip install /app/python/dist/*.whl

# Copy UI build artifacts
COPY --from=ui-builder /app/ui/dist/ /app/ui/dist/

# Create non-root user
RUN useradd --create-home --shell /bin/bash bedrock
USER bedrock

# Expose ports
EXPOSE 8000 5173

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8000/health || exit 1

# Set environment variables
ENV PYTHONPATH=/app/python/src
ENV BEDROCK_UI_PATH=/app/ui/dist
ENV BEDROCK_HOST=0.0.0.0
ENV BEDROCK_PORT=8000

# Copy startup scripts
COPY docker/ /app/docker/
RUN chmod +x /app/docker/*.sh

# Start the application
CMD ["/app/docker/start.sh"]
