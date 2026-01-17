"""
Query engine for bedrock code graphs.
"""

from typing import List, Dict, Any, Optional
from .core import CodeGraph


class QueryEngine:
    """
    High-level query interface for bedrock code graphs.

    Provides convenient methods for common code analysis queries.
    """

    def __init__(self, graph: CodeGraph):
        """Initialize the query engine with a code graph."""
        self.graph = graph

    def find_functions(self, name_pattern: Optional[str] = None) -> List[Any]:
        """Find functions matching a name pattern."""
        if name_pattern:
            return self.graph.query(f"fn {name_pattern}")
        else:
            return self.graph.query("fn")

    def find_classes(self, name_pattern: Optional[str] = None) -> List[Any]:
        """Find classes matching a name pattern."""
        if name_pattern:
            return self.graph.query(f"class {name_pattern}")
        else:
            return self.graph.query("class")

    def find_structs(self, name_pattern: Optional[str] = None) -> List[Any]:
        """Find structs matching a name pattern."""
        if name_pattern:
            return self.graph.query(f"struct {name_pattern}")
        else:
            return self.graph.query("struct")

    def find_public_symbols(self) -> List[Any]:
        """Find all public symbols."""
        results = []
        for symbol_type in ["fn", "class", "struct"]:
            type_results = self.graph.query(symbol_type)
            for r in type_results:
                if hasattr(r, 'symbol') and r.symbol:
                    if r.symbol.visibility == "public":
                        results.append(r)
                elif hasattr(r, 'is_symbol') and r.is_symbol():
                    symbol = r.symbol
                    if symbol and symbol.visibility == "public":
                        results.append(r)
        return results

    def find_symbols_in_file(self, file_path: str) -> List[Any]:
        """Find all symbols defined in a specific file."""
        all_symbols = []
        for symbol_type in ["fn", "class", "struct"]:
            type_results = self.graph.query(symbol_type)
            for r in type_results:
                if hasattr(r, 'symbol') and r.symbol:
                    if r.symbol.file_path == file_path:
                        all_symbols.append(r)
        return all_symbols

    def count_symbols(self, symbol_type: Optional[str] = None) -> int:
        """Count symbols of a specific type or all symbols."""
        if symbol_type:
            result = self.graph.query(f"count {symbol_type}")
        else:
            result = self.graph.query("count symbols")

        if result:
            r = result[0]
            if hasattr(r, 'count') and r.count is not None:
                return r.count
            elif hasattr(r, 'is_count') and r.is_count():
                return r.count or 0
        return 0

    def get_call_graph(self, function_name: str) -> List[Any]:
        """Get call graph for a specific function."""
        return self.graph.query(f"{function_name} ->")

    def get_dependencies(self, symbol_name: str) -> List[Any]:
        """Get dependencies for a specific symbol."""
        return self.graph.query(symbol_name)

    def search(self, query: str) -> List[Any]:
        """Execute a raw query against the code graph."""
        return self.graph.query(query)
