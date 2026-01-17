#!/bin/bash

# Simple Bedrock Startup - No virtual environment required

set -e

echo "🚀 Starting Bedrock Platform (Simple Mode)..."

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

# Install Python dependencies directly (no venv)
echo -e "${BLUE}Installing Python dependencies...${NC}"
pip3 install --break-system-packages fastapi uvicorn python-multipart pydantic || {
    echo -e "${RED}Failed to install API dependencies${NC}"
    echo -e "${YELLOW}Try: pip3 install --user fastapi uvicorn python-multipart pydantic${NC}"
    exit 1
}

# Setup UI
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

# Create a simple mock core module since we don't have Rust bindings yet
if [ ! -f "src/bedrock/core.py" ]; then
    echo "Creating mock core module..."
    cat > src/bedrock/core.py << 'EOF'
"""
Mock core module for development
"""

class Symbol:
    def __init__(self, name, kind, visibility, file_path, line):
        self.name = name
        self.kind = kind
        self.visibility = visibility
        self.file_path = file_path
        self.line = line

class Relationship:
    def __init__(self, source, target, kind):
        self.source = source
        self.target = target
        self.kind = kind

class CodeGraph:
    def __init__(self):
        self.symbols = []
        self.relationships = []
    
    def add_symbol(self, name, kind, visibility="public", file_path="", line=1):
        symbol = Symbol(name, kind, visibility, file_path, line)
        self.symbols.append(symbol)
        return len(self.symbols) - 1
    
    def add_relationship(self, source, target, kind):
        rel = Relationship(source, target, kind)
        self.relationships.append(rel)
    
    def query(self, query_str):
        # Simple mock query implementation
        results = []
        query_lower = query_str.lower()
        
        if query_lower.startswith('count '):
            target = query_lower[6:].strip()
            if target == 'functions':
                count = len([s for s in self.symbols if s.kind == 'function'])
            elif target == 'classes':
                count = len([s for s in self.symbols if s.kind == 'class'])
            elif target == 'structs':
                count = len([s for s in self.symbols if s.kind == 'struct'])
            else:
                count = len(self.symbols)
            results.append(count)
        else:
            # Symbol search
            for symbol in self.symbols:
                if query_lower in symbol.name.lower():
                    results.append(symbol)
        
        return results
    
    def stats(self):
        from collections import namedtuple
        Stats = namedtuple('Stats', ['file_count', 'symbol_count', 'edge_count'])
        files = set(s.file_path for s in self.symbols)
        return Stats(len(files), len(self.symbols), len(self.relationships))

def index_codebase(path, include_patterns=None, exclude_patterns=None):
    """Mock implementation - returns sample data"""
    graph = CodeGraph()
    
    # Add some sample symbols
    graph.add_symbol("main", "function", "public", "src/main.rs", 1)
    graph.add_symbol("calculate", "function", "public", "src/math.rs", 10)
    graph.add_symbol("Result", "struct", "public", "src/result.rs", 5)
    graph.add_symbol("Parser", "class", "public", "src/parser.py", 1)
    graph.add_symbol("process", "function", "private", "src/processor.rs", 15)
    
    # Add some relationships
    graph.add_relationship(0, 1, "calls")  # main -> calculate
    graph.add_relationship(1, 2, "returns")  # calculate -> Result
    graph.add_relationship(0, 3, "uses")  # main -> Parser
    
    return graph

def load_graph(path):
    """Mock implementation"""
    return index_codebase(".")

def save_graph(graph, path):
    """Mock implementation"""
    import json
    data = {
        "symbols": [
            {
                "name": s.name,
                "kind": s.kind,
                "visibility": s.visibility,
                "file_path": s.file_path,
                "line": s.line
            }
            for s in graph.symbols
        ],
        "edges": [
            {
                "source": str(r.source),
                "target": str(r.target),
                "kind": r.kind
            }
            for r in graph.relationships
        ]
    }
    with open(path, 'w') as f:
        json.dump(data, f, indent=2)
EOF
fi

# Start the API server
python3 -m uvicorn src.bedrock.api:app --host 0.0.0.0 --port 8000 --reload &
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
