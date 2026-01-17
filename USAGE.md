# Bedrock Platform Usage Guide

## 🚀 Quick Start

### Method 1: One-Command Startup (Recommended)
```bash
./start.sh
```
This will:
- Install all dependencies
- Build the Rust core
- Start the API server
- Serve the UI
- Open http://localhost:8000/ui

### Method 2: Manual Setup
```bash
# 1. Install Python dependencies
cd python
python3 -m venv venv
source venv/bin/activate
pip install -e .[dev]
cd ..

# 2. Install UI dependencies
cd ui
npm install
npm run build
cd ..

# 3. Build Rust core
cd core
cargo build --release
cd ..

# 4. Start API server
cd python
source venv/bin/activate
python -m uvicorn src.bedrock.api:app --host 0.0.0.0 --port 8000 --reload
```

## 📁 File Support

### ✅ **Source Files (Auto-Indexed)**
Drop these files directly into the UI:
- **`.rs`** - Rust source code
- **`.py`** - Python source code  
- **`.ts`** - TypeScript source code
- **`.js`** - JavaScript source code
- **`.java`** - Java source code
- **`.cpp/.c`** - C/C++ source code
- **`.go`** - Go source code

### ✅ **Index Files (Direct Loading)**
- **`.json`** - Pre-generated bedrock index files

## 🎯 **Usage Examples**

### **Web Interface (Easiest)**
1. Open http://localhost:8000/ui
2. **Drag & drop** your `.rs` file
3. **Watch it get auto-indexed** ✨
4. **Query** with patterns like:
   - `fn` - Find all functions
   - `calculate` - Find symbols named "calculate"
   - `count functions` - Count all functions

### **Command Line Interface**
```bash
# Index a directory
cd python
python ../cli.py index /path/to/rust/project --output project.json

# Query the results
python ../cli.py query project.json "fn"
python ../cli.py query project.json "count functions"

# Get info about a graph
python ../cli.py info project.json

# Start API server
python ../cli.py server --port 8000
```

### **Python API**
```python
from bedrock import index_codebase, save_graph, load_graph

# Index a directory
graph = index_codebase('/path/to/project')

# Query the graph
results = graph.query('fn')
count_results = graph.query('count functions')

# Save for later
save_graph(graph, 'project.json')

# Load existing graph
loaded_graph = load_graph('project.json')
```

### **REST API**
```bash
# Index a directory via API
curl -X POST http://localhost:8000/api/index \
  -H "Content-Type: application/json" \
  -d '{"path": "/path/to/project"}'

# Upload and index a file
curl -X POST http://localhost:8000/api/upload \
  -F "file=@/path/to/main.rs"

# Query a graph
curl -X POST http://localhost:8000/api/query \
  -H "Content-Type: application/json" \
  -d '{"query": "fn", "graph_data": {...}}'
```

## 🔍 **Query Patterns**

### **Basic Queries**
- `fn` - All functions
- `class` - All classes  
- `struct` - All structs
- `calculate` - Symbols named "calculate"
- `test` - Symbols containing "test"

### **Count Queries**
- `count functions` - Number of functions
- `count classes` - Number of classes
- `count symbols` - Total symbols

### **Advanced Queries** (Future)
- `main → parse` - Call paths from main to parse
- `calls:calculate` - Things that call calculate
- `file:src/main.rs` - Symbols in specific file

## 📊 **Output Formats**

### **Web Interface**
- Interactive graph visualization
- Animated query results
- Real-time statistics
- Drag-and-drop file handling

### **Command Line**
- Table format (default)
- JSON format (`--format json`)
- Export to DOT, GraphML, GEXF

### **API**
- JSON responses
- RESTful endpoints
- Swagger documentation at /docs

## 🛠️ **Configuration**

### **File Patterns**
```bash
# Include only specific files
bedrock index /path --include "*.rs" "*.py"

# Exclude test files
bedrock index /path --exclude "test_*" "*_test.*"

# Combined patterns
bedrock index /path --include "*.rs" --exclude "test_*"
```

### **API Server**
```bash
# Custom host/port
bedrock server --host 127.0.0.1 --port 9000

# Enable auto-reload for development
bedrock server --reload
```

## 🐛 **Troubleshooting**

### **Common Issues**

**"File not supported"**
- Make sure file extension is in the supported list
- Check that the file isn't empty

**"Indexing failed"**
- Check the file has valid syntax
- Ensure the file isn't too large (>10MB)

**"API server not responding"**
- Check if port 8000 is available
- Verify dependencies are installed

**"UI not loading"**
- Ensure API server is running first
- Check browser console for errors

### **Debug Mode**
```bash
# Enable verbose logging
bedrock index /path --verbose

# Check API health
curl http://localhost:8000/health

# View API logs
tail -f bedrock.log
```

## 📚 **Examples**

### **Analyze a Rust Project**
```bash
# Method 1: Web UI
./start.sh
# Open http://localhost:8000/ui
# Drag your main.rs file

# Method 2: CLI
cd python
python ../cli.py index /path/to/rust/project --output rust_project.json
python ../cli.py query rust_project.json "fn"
python ../cli.py query rust_project.json "struct"
```

### **Analyze a Python Project**
```bash
# Web UI - just drop .py files
# CLI
bedrock index /path/to/python/project
bedrock query bedrock_output.json "class"
bedrock query bedrock_output.json "count functions"
```

### **Export to Other Tools**
```bash
# Export to DOT (Graphviz)
bedrock convert project.json --format dot --output project.dot
dot -Tpng project.dot -o project.png

# Export to GraphML (yEd, Gephi)
bedrock convert project.json --format graphml --output project.graphml
```

## 🎨 **UI Features**

### **Interactive Visualization**
- **Zoom & pan** - Mouse wheel + drag
- **Node hover** - Shows symbol details
- **Click to focus** - Center on specific symbols
- **Animated queries** - Results slide in smoothly

### **Smart Query Examples**
- **Auto-generated** from your data
- **Contextual** - Based on actual symbols
- **Click-to-use** - One-click query filling

### **Real-time Statistics**
- **Entity count** - Total symbols + relationships
- **File breakdown** - Number of source files
- **Language support** - Programming languages used
- **Type distribution** - Most common symbol types

## 🚀 **Next Steps**

1. **Try the web UI** - Drop a source file and watch it work
2. **Explore the CLI** - Index your own project
3. **Check the API docs** - Visit /docs for REST API
4. **Export data** - Convert to other formats for analysis

Need help? Check the console logs or create an issue!
