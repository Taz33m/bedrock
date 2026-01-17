#!/bin/bash

# Bedrock Platform Startup Script
# Starts the complete bedrock platform with API server and UI

set -e

echo "🚀 Starting Bedrock Platform..."

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Check if we're in the right directory
if [ ! -f "python/pyproject.toml" ] || [ ! -d "ui" ]; then
    echo -e "${RED}Error: Please run this script from the bedrock root directory${NC}"
    echo -e "${RED}Expected to find python/pyproject.toml and ui/ directory${NC}"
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

if ! command_exists npm; then
    echo -e "${RED}Error: npm is required but not installed${NC}"
    exit 1
fi

# Install Python dependencies
echo -e "${BLUE}Installing Python dependencies...${NC}"
cd python

# Create virtual environment if it doesn't exist
if [ ! -d "venv" ]; then
    echo "Creating Python virtual environment..."
    python3 -m venv venv || {
        echo -e "${RED}Failed to create virtual environment${NC}"
        exit 1
    }
fi

# Check if activate script exists
if [ ! -f "venv/bin/activate" ]; then
    echo -e "${RED}Error: Virtual environment activation script not found${NC}"
    echo -e "${RED}Please remove python/venv and try again${NC}"
    exit 1
fi

source venv/bin/activate
echo "Virtual environment activated successfully"

# Upgrade pip first
pip install --upgrade pip || echo "Pip upgrade failed, continuing..."
# Install bedrock
pip install -e .[dev] || {
    echo -e "${RED}Failed to install bedrock package${NC}"
    exit 1
}
cd ..

# Install UI dependencies
echo -e "${BLUE}Installing UI dependencies...${NC}"
cd ui
if [ ! -d "node_modules" ]; then
    npm install
fi
npm run build
cd ..

# Build Rust core
echo -e "${BLUE}Building Rust core...${NC}"
cd core
cargo build --release
cd ..

# Start the API server
echo -e "${GREEN}Starting Bedrock API server...${NC}"
cd python
source venv/bin/activate
python -m uvicorn src.bedrock.api:app --host 0.0.0.0 --port 8000 --reload &
API_PID=$!
cd ..

# Wait a moment for the API server to start
sleep 2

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
echo -e "${BLUE}Usage examples:${NC}"
echo -e "  1. Drop a .rs file in the UI - it will be auto-indexed!"
echo -e "  2. Use the CLI: ${YELLOW}cd python && python ../cli.py index /path/to/project${NC}"
echo -e "  3. Query API: ${YELLOW}curl -X POST http://localhost:8000/api/query -d '{\"query\":\"fn\",\"graph_data\":{...}}'${NC}"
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
