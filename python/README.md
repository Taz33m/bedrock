# Bedrock Python API

Python bindings for the Bedrock deterministic code intelligence platform.

## Installation

```bash
# Install from source
cd python
pip install -e .

# Or install in development mode with build dependencies
pip install -e ".[dev]"
```

## Quick Start

```python
import bedrock

# Index a codebase
graph = bedrock.index_codebase("/path/to/your/code")

# Get statistics
stats = graph.stats()
print(f"Files: {stats['file_count']}")
print(f"Symbols: {stats['symbol_count']}")

# Query the codebase
functions = graph.query("fn")
classes = graph.query("class")

# Use the high-level query engine
from bedrock import QueryEngine
engine = QueryEngine(graph)

# Find all public functions
public_functions = engine.find_public_symbols()

# Find symbols in a specific file
file_symbols = engine.find_symbols_in_file("src/main.rs")
```

## API Reference

### Core Functions

- `bedrock.index_codebase(path)`: Index a codebase directory
- `bedrock.load_graph(path)`: Load a saved graph
- `bedrock.save_graph(graph, path)`: Save a graph to file

### CodeGraph Class

- `stats()`: Get graph statistics
- `find_symbols(name)`: Find symbols by name
- `query(query_string)`: Execute raw queries

### QueryEngine Class

- `find_functions(pattern)`: Find functions
- `find_classes(pattern)`: Find classes  
- `find_structs(pattern)`: Find structs
- `find_public_symbols()`: Find all public symbols
- `find_symbols_in_file(path)`: Find symbols in specific file
- `count_symbols(type)`: Count symbols
- `search(query)`: Execute raw queries

## Query Language

The query language supports simple patterns:

- `fn [name]`: Find functions
- `class [name]`: Find classes
- `struct [name]`: Find structs
- `count [type]`: Count items
- `symbol -> target`: Find call paths

## Examples

```python
# Find all functions
functions = graph.query("fn")

# Find functions named "process"
process_functions = graph.query("fn process")

# Count all functions
function_count = graph.query("count functions")

# Find call paths
call_paths = graph.query("main -> parse -> execute")
```
