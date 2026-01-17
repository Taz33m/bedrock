# bedrock

![bedrock logo](logo.png)

A deterministic, end-to-end code intelligence platform that understands large codebases structurally and exposes that understanding via a fast Rust core, a thin Python interface, and a focused TypeScript UI — no LLM dependency.

## Architecture

```
Filesystem
   ↓
Rust Core (Indexer + Analyzer)
   ↓
Persistent Code Graph
   ↓
Query Engine
   ↓
Python API        TypeScript UI
```

## Quick Start

```bash
# Build the Rust core
cd core && cargo build --release

# Install Python bindings
cd python && pip install -e .

# Run the UI (optional)
cd ui && npm install && npm start
```

## Usage

```python
import bedrock

# Index a repository
bedrock.index("repo/")

# Query the code graph
results = bedrock.query("fn modifies(State)")
```

## Development

- **Rust Core**: `core/` - File traversal, parsing, symbol resolution, query engine
- **Python API**: `python/` - Thin bindings over Rust core
- **TypeScript UI**: `ui/` - Graph visualization and query interface

## Principles

- Structure before intelligence
- Determinism before automation  
- DX before cleverness
