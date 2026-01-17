"""
Bedrock core functionality - Python bindings to the Rust core.
"""

from typing import Optional, List, Any
from pathlib import Path

# Try to import the compiled Rust extension
try:
    from bedrock._core import (
        CodeGraph as _RustCodeGraph,
        GraphStats,
        Symbol,
        QueryResult,
        index_codebase as _rust_index_codebase,
        load_graph as _rust_load_graph,
        save_graph as _rust_save_graph,
    )
    _HAS_RUST_BINDINGS = True
except ImportError as e:
    _HAS_RUST_BINDINGS = False
    _IMPORT_ERROR = str(e)


class CodeGraph:
    """
    Python wrapper for the bedrock code graph.

    Provides access to indexed codebase structure including symbols,
    files, and their relationships.
    """

    def __init__(self, inner=None):
        """Initialize a CodeGraph wrapper."""
        if not _HAS_RUST_BINDINGS:
            raise ImportError(
                f"Rust bindings not available. Build with: cd core && maturin develop --features python\n"
                f"Original error: {_IMPORT_ERROR}"
            )
        self._inner = inner

    def stats(self) -> 'GraphStats':
        """Get statistics about the graph."""
        return self._inner.stats()

    def find_symbols(self, name: str) -> List['Symbol']:
        """Find symbols by name."""
        return self._inner.find_symbols(name)

    def query(self, query_str: str) -> List['QueryResult']:
        """
        Execute a query against the graph.

        Query syntax:
        - `fn [name]` - Find functions
        - `class [name]` - Find classes
        - `struct [name]` - Find structs
        - `count functions|classes|structs|files` - Count symbols
        - `symbol -> target` - Find call paths
        - `name` - Search for symbols by name
        """
        return self._inner.query(query_str)

    def save(self, path: str) -> None:
        """Save the graph to a JSON file."""
        _rust_save_graph(self._inner, path)


def index_codebase(
    path: str,
    include_patterns: Optional[List[str]] = None,
    exclude_patterns: Optional[List[str]] = None
) -> CodeGraph:
    """
    Index a codebase directory and build a code graph.

    Args:
        path: Path to the directory to index
        include_patterns: Optional glob patterns to include (not yet implemented)
        exclude_patterns: Optional glob patterns to exclude (not yet implemented)

    Returns:
        A CodeGraph containing the indexed codebase structure

    Raises:
        ImportError: If Rust bindings are not available
        RuntimeError: If indexing fails
    """
    if not _HAS_RUST_BINDINGS:
        raise ImportError(
            f"Rust bindings not available. Build with: cd core && maturin develop --features python\n"
            f"Original error: {_IMPORT_ERROR}"
        )

    inner = _rust_index_codebase(str(path))
    return CodeGraph(inner=inner)


def load_graph(path: str) -> CodeGraph:
    """
    Load a previously saved graph from a JSON file.

    Args:
        path: Path to the JSON graph file

    Returns:
        A CodeGraph loaded from the file

    Raises:
        ImportError: If Rust bindings are not available
        IOError: If the file cannot be read
        RuntimeError: If the file format is invalid
    """
    if not _HAS_RUST_BINDINGS:
        raise ImportError(
            f"Rust bindings not available. Build with: cd core && maturin develop --features python\n"
            f"Original error: {_IMPORT_ERROR}"
        )

    inner = _rust_load_graph(str(path))
    return CodeGraph(inner=inner)


def save_graph(graph: CodeGraph, path: str) -> None:
    """
    Save a graph to a JSON file.

    Args:
        graph: The CodeGraph to save
        path: Path to save the JSON file

    Raises:
        ImportError: If Rust bindings are not available
        IOError: If the file cannot be written
    """
    if not _HAS_RUST_BINDINGS:
        raise ImportError(
            f"Rust bindings not available. Build with: cd core && maturin develop --features python\n"
            f"Original error: {_IMPORT_ERROR}"
        )

    _rust_save_graph(graph._inner, str(path))


# Re-export types from Rust bindings when available
__all__ = [
    'CodeGraph',
    'index_codebase',
    'load_graph',
    'save_graph',
]

if _HAS_RUST_BINDINGS:
    __all__.extend(['GraphStats', 'Symbol', 'QueryResult'])
