# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Bedrock is a deterministic, end-to-end code intelligence platform that understands large codebases structurally. It exposes that understanding via a fast Rust core, thin Python bindings, and a TypeScript UI. No LLM dependency.

## Architecture

```
Filesystem → Rust Core (Indexer + Parser) → Code Graph → Query Engine → Python API / TypeScript UI
```

**Three-layer structure:**
- `core/` - Rust core: file traversal, tree-sitter parsing, symbol resolution, query engine
- `python/` - Python API: thin bindings over Rust core via PyO3/maturin, plus FastAPI server
- `ui/` - TypeScript UI: D3.js graph visualization, Vite-based, Lit web components

## Common Commands

### Build
```bash
# Rust core
cd core && cargo build --release

# Python (requires maturin)
cd python && pip install -e .      # development install
cd python && maturin build --release  # wheel build

# UI
cd ui && npm install && npm run build
```

### Test
```bash
# Rust
cd core && cargo test

# Python
cd python && python -m pytest tests/ -v

# UI
cd ui && npm run test
```

### Development
```bash
# UI dev server (http://localhost:5173)
cd ui && npm run dev

# Python API server
cd python && python cli.py serve
```

### Makefile shortcuts
```bash
make build-all      # Build all components
make test-all       # Run all tests
make install-all    # Install all dependencies
make dev-ui         # Start UI dev server
make lint           # Lint all code (cargo clippy, ruff, eslint)
make format         # Format all code (cargo fmt, black)
```

## Key Source Files

### Rust Core (`core/src/`)
- `lib.rs` - Entry points: `index_codebase()`, `execute_query()`
- `indexer.rs` - Directory traversal and file indexing
- `parser.rs` - Tree-sitter parsing for Rust/Python/TypeScript
- `graph.rs` - Code graph data structure (petgraph-based)
- `query.rs` - Query engine implementation
- `symbol.rs` - Symbol types and resolution
- `python.rs` - PyO3 bindings (enabled with `--features python`)

### Python (`python/src/bedrock/`)
- `core.py` - `CodeGraph` class, `index_codebase()`, `load_graph()`, `save_graph()`
- `query.py` - `QueryEngine` high-level query interface
- `api.py` - FastAPI REST server
- `cli.py` - CLI entry point (`bedrock` command)

### UI (`ui/src/`)
- `main.ts` - Application entry point
- `types.ts` - TypeScript interfaces (`GraphNode`, `GraphEdge`, `GraphData`)
- `components/GraphVisualization.ts` - D3.js force-directed graph
- `components/QueryInterface.ts` - Query input component
- `components/StatsPanel.ts` - Statistics display

## Query Language

Simple pattern-based queries:
- `fn [name]` - Find functions
- `class [name]` - Find classes
- `struct [name]` - Find structs
- `count [type]` - Count symbols
- `symbol -> target` - Find call paths

## Dependencies

- **Rust**: tree-sitter (parsing), petgraph (graph), serde (serialization), rayon (parallelism), pyo3 (Python bindings)
- **Python**: FastAPI, uvicorn, pydantic, maturin (build)
- **UI**: Vite, TypeScript, D3.js, Lit
