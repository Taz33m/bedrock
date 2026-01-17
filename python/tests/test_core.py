"""
Tests for bedrock core functionality.
"""

import pytest
import tempfile
import os
from pathlib import Path


# Skip all tests if Rust bindings are not available
try:
    import bedrock
    from bedrock import index_codebase, load_graph, save_graph
    RUST_BINDINGS_AVAILABLE = True
except ImportError:
    RUST_BINDINGS_AVAILABLE = False


pytestmark = pytest.mark.skipif(
    not RUST_BINDINGS_AVAILABLE,
    reason="Rust bindings not available. Build with: cd core && maturin develop --features python"
)


def test_index_codebase():
    """Test basic codebase indexing."""
    with tempfile.TemporaryDirectory() as temp_dir:
        # Create a simple Python file
        test_file = Path(temp_dir) / "test.py"
        test_file.write_text("""
def hello_world():
    print("Hello, World!")

class TestClass:
    def method(self):
        pass

def another_function():
    return TestClass().method()
""")

        # Index the directory
        graph = index_codebase(temp_dir)

        # Check that we got some results
        stats = graph.stats()
        assert stats.file_count >= 1
        assert stats.symbol_count >= 0


def test_query_functions():
    """Test querying for functions."""
    with tempfile.TemporaryDirectory() as temp_dir:
        # Create a simple Python file
        test_file = Path(temp_dir) / "test.py"
        test_file.write_text("""
def function_one():
    pass

def function_two():
    return function_one()
""")

        # Index the directory
        graph = index_codebase(temp_dir)

        # Query for functions
        functions = graph.query("fn")
        assert isinstance(functions, list)


def test_save_load_graph():
    """Test saving and loading graphs."""
    with tempfile.TemporaryDirectory() as temp_dir:
        # Create a simple test file
        test_file = Path(temp_dir) / "test.py"
        test_file.write_text("def test(): pass")

        # Index and save
        graph = index_codebase(temp_dir)
        saved_path = Path(temp_dir) / "saved_graph.json"
        graph.save(str(saved_path))

        # Verify file was created
        assert saved_path.exists()

        # Load and verify
        loaded_graph = load_graph(str(saved_path))

        original_stats = graph.stats()
        loaded_stats = loaded_graph.stats()

        assert original_stats.file_count == loaded_stats.file_count


def test_query_engine():
    """Test the query interface on CodeGraph."""
    with tempfile.TemporaryDirectory() as temp_dir:
        # Create a test file with various symbols
        test_file = Path(temp_dir) / "test.py"
        test_file.write_text("""
def public_function():
    pass

class PublicClass:
    def method(self):
        pass

def _private_function():
    pass
""")

        # Index and test query methods
        graph = index_codebase(temp_dir)

        # Test function queries
        functions = graph.query("fn")
        assert isinstance(functions, list)

        # Test class queries
        classes = graph.query("class")
        assert isinstance(classes, list)

        # Test count queries
        count_result = graph.query("count functions")
        assert isinstance(count_result, list)


if __name__ == "__main__":
    pytest.main([__file__])
