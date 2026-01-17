"""
Real Python bindings for bedrock core.
This will be replaced by the compiled Rust extension.
"""

# Import the actual Rust extension when built
try:
    from . import _core
except ImportError:
    raise ImportError(
        "Failed to import bedrock Rust extension. "
        "This means the package wasn't built properly. "
        "Try running 'maturin develop' or 'pip install -e .' from the python directory."
    )

# Re-export the Rust classes and functions
PyCodeGraph = _core.PyCodeGraph
index_codebase = _core.index_codebase
load_graph = _core.load_graph
save_graph = _core.save_graph
