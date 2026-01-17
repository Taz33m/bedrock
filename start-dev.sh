#!/bin/bash

# Bedrock Platform Development Startup Script
# Quick start for development - minimal setup

set -e

echo "🚀 Starting Bedrock Platform (Development Mode)..."

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Check if we're in the right directory
if [ ! -f "python/pyproject.toml" ] || [ ! -d "ui" ]; then
    echo -e "${RED}Error: Please run this script from the bedrock root directory${NC}"
    exit 1
fi

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check dependencies
echo -e "${BLUE}Checking dependencies...${NC}"

if ! command_exists python3; then
    echo -e "${RED}Error: Python 3 is required but not installed${NC}"
    exit 1
fi

if ! command_exists node; then
    echo -e "${RED}Error: Node.js is required but not installed${NC}"
    exit 1
fi

# Quick Python setup
echo -e "${BLUE}Setting up Python environment...${NC}"
cd python

# Create venv if it doesn't exist
if [ ! -d "venv" ]; then
    echo "Creating virtual environment..."
    python3 -m venv venv
fi

# Activate and install minimal dependencies
source venv/bin/activate

# Install only what's needed for the API
pip install fastapi uvicorn python-multipart pydantic || {
    echo -e "${RED}Failed to install API dependencies${NC}"
    exit 1
}

cd ..

# Quick UI setup
echo -e "${BLUE}Setting up UI...${NC}"
cd ui

# Install UI dependencies if needed
if [ ! -d "node_modules" ]; then
    npm install
fi

# Build UI
npm run build || {
    echo -e "${RED}Failed to build UI${NC}"
    exit 1
}

cd ..

# Start the API server
echo -e "${GREEN}Starting Bedrock API server...${NC}"
cd python
source venv/bin/activate
python -m uvicorn src.bedrock.api:app --host 0.0.0.0 --port 8000 --reload &
API_PID=$!
cd ..

# Wait a moment for the API server to start
sleep 3

# Check if API server is running
if curl -s http://localhost:8000/health > /dev/null; then
    echo -e "${GREEN}✅ API server is running on http://localhost:8000${NC}"
else
    echo -e "${RED}❌ API server failed to start${NC}"
    kill $API_PID 2>/dev/null || true
    exit 1
fi

echo -e "${GREEN}🎉 Bedrock Platform is ready!${NC}"
echo ""
echo -e "${BLUE}Available services:${NC}"
echo -e "  🌐 API Server: ${YELLOW}http://localhost:8000${NC}"
echo -e "  📚 API Docs:   ${YELLOW}http://localhost:8000/docs${NC}"
echo -e "  🎨 UI:         ${YELLOW}http://localhost:8000/ui${NC}"
echo ""
echo -e "${BLUE}Usage:${NC}"
echo -e "  1. Open http://localhost:8000/ui"
echo -e "  2. Drop a .rs file - it will be auto-indexed!"
echo -e "  3. Query with patterns like 'fn' or 'calculate'"
echo ""
echo -e "${BLUE}Press Ctrl+C to stop the server${NC}"

# Function to cleanup on exit
cleanup() {
    echo -e "\n${YELLOW}Shutting down Bedrock Platform...${NC}"
    kill $API_PID 2>/dev/null || true
    echo -e "${GREEN}✅ Server stopped${NC}"
    exit 0
}

# Set trap for cleanup
trap cleanup SIGINT SIGTERM

# Wait for the API server process
wait $API_PID
