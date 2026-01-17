"""
Integration tests for bedrock Python API.
Tests the full pipeline from indexing to querying.
"""

import pytest
import tempfile
import json
from pathlib import Path


# Skip all tests if Rust bindings are not available
try:
    from bedrock import CodeGraph, index_codebase, load_graph, save_graph
    RUST_BINDINGS_AVAILABLE = True
except ImportError:
    RUST_BINDINGS_AVAILABLE = False


pytestmark = pytest.mark.skipif(
    not RUST_BINDINGS_AVAILABLE,
    reason="Rust bindings not available. Build with: cd core && maturin develop --features python"
)


class TestCodeGraph:
    """Test CodeGraph functionality."""

    def test_stats(self):
        """Test that stats returns expected structure."""
        with tempfile.TemporaryDirectory() as temp_dir:
            temp_path = Path(temp_dir)
            test_file = temp_path / "test.py"
            test_file.write_text("def hello(): pass")

            graph = index_codebase(str(temp_path))
            stats = graph.stats()

            assert hasattr(stats, 'file_count')
            assert hasattr(stats, 'symbol_count')
            assert hasattr(stats, 'edge_count')
            assert stats.file_count >= 0
            assert stats.symbol_count >= 0

    def test_find_symbols(self):
        """Test symbol finding functionality."""
        with tempfile.TemporaryDirectory() as temp_dir:
            temp_path = Path(temp_dir)
            test_file = temp_path / "test.py"
            test_file.write_text("def hello_world(): pass\ndef hello_there(): pass")

            graph = index_codebase(str(temp_path))
            symbols = graph.find_symbols("hello")

            assert isinstance(symbols, list)

    def test_query(self):
        """Test query execution."""
        with tempfile.TemporaryDirectory() as temp_dir:
            temp_path = Path(temp_dir)
            test_file = temp_path / "test.py"
            test_file.write_text("def my_function(): pass")

            graph = index_codebase(str(temp_path))
            results = graph.query("fn")

            assert isinstance(results, list)

    def test_save_load(self):
        """Test graph persistence."""
        with tempfile.TemporaryDirectory() as temp_dir:
            temp_path = Path(temp_dir)
            test_file = temp_path / "test.py"
            test_file.write_text("def my_function(): pass")

            graph = index_codebase(str(temp_path))
            save_path = temp_path / "graph.json"
            graph.save(str(save_path))

            assert save_path.exists()

            loaded_graph = load_graph(str(save_path))
            assert loaded_graph is not None


def test_index_codebase_with_real_files():
    """Test indexing a directory with actual code files."""
    with tempfile.TemporaryDirectory() as temp_dir:
        temp_path = Path(temp_dir)

        # Create a Python file
        test_file = temp_path / "test.py"
        test_file.write_text("""
def hello_world():
    print("Hello, World!")

class TestClass:
    def method(self):
        pass

def another_function():
    return TestClass().method()

def main():
    hello_world()
    another_function()
""")

        # Index the directory
        graph = index_codebase(str(temp_path))

        # Check that we got some results
        stats = graph.stats()
        assert stats.file_count >= 1

        # Test queries
        results = graph.query("fn")
        assert isinstance(results, list)


def test_graph_persistence():
    """Test saving and loading graphs."""
    with tempfile.TemporaryDirectory() as temp_dir:
        temp_path = Path(temp_dir)

        # Create test files
        file1 = temp_path / "module1.py"
        file1.write_text("def func1(): pass\ndef func2(): pass")

        file2 = temp_path / "module2.py"
        file2.write_text("class Class1: pass\nclass Class2: pass")

        # Index and save
        graph = index_codebase(str(temp_path))
        original_stats = graph.stats()

        save_path = temp_path / "graph.json"
        graph.save(str(save_path))

        # Verify file was created
        assert save_path.exists()

        # Load and verify
        loaded_graph = load_graph(str(save_path))
        loaded_stats = loaded_graph.stats()

        # Verify stats are preserved
        assert original_stats.file_count == loaded_stats.file_count


def test_error_handling():
    """Test error handling in Python API."""
    # Test non-existent directory
    with pytest.raises(Exception):
        index_codebase("/nonexistent/path/that/does/not/exist")


def test_empty_directory():
    """Test handling of empty directories."""
    with tempfile.TemporaryDirectory() as temp_dir:
        graph = index_codebase(temp_dir)
        stats = graph.stats()

        assert stats.file_count == 0
        assert stats.symbol_count == 0
        assert stats.edge_count == 0


def test_cross_file_symbol_resolution():
    """Test symbol resolution across files."""
    with tempfile.TemporaryDirectory() as temp_dir:
        temp_path = Path(temp_dir)

        # Create files with cross-file references
        file1 = temp_path / "module1.py"
        file1.write_text("""
from module2 import TestClass

def create_test():
    return TestClass(42)
""")

        file2 = temp_path / "module2.py"
        file2.write_text("""
class TestClass:
    def __init__(self, value):
        self.value = value

    def get_value(self):
        return self.value
""")

        # Index and query
        graph = index_codebase(str(temp_path))
        results = graph.query("TestClass")

        assert isinstance(results, list)


def test_incremental_indexing():
    """Test incremental indexing capabilities."""
    with tempfile.TemporaryDirectory() as temp_dir:
        temp_path = Path(temp_dir)

        # Create initial file
        file1 = temp_path / "initial.py"
        file1.write_text("def initial_fn(): return 42")

        # Index first time
        graph1 = index_codebase(str(temp_path))
        stats1 = graph1.stats()
        assert stats1.file_count == 1

        # Add another file
        file2 = temp_path / "added.py"
        file2.write_text("def added_fn(): return 84")

        # Index again
        graph2 = index_codebase(str(temp_path))
        stats2 = graph2.stats()
        assert stats2.file_count == 2


def test_query_patterns():
    """Test various query patterns."""
    with tempfile.TemporaryDirectory() as temp_dir:
        temp_path = Path(temp_dir)

        # Create comprehensive test file
        test_file = temp_path / "comprehensive.py"
        test_file.write_text("""
# Public API
def public_function():
    return "public"

# Private API
def _private_function():
    return "private"

class PublicClass:
    def public_method(self):
        pass

    def _private_method(self):
        pass
""")

        # Index and test various queries
        graph = index_codebase(str(temp_path))

        # Test function queries
        all_functions = graph.query("fn")
        assert isinstance(all_functions, list)

        # Test class queries
        all_classes = graph.query("class")
        assert isinstance(all_classes, list)

        # Test count queries
        function_count = graph.query("count functions")
        assert isinstance(function_count, list)


if __name__ == "__main__":
    pytest.main([__file__])
