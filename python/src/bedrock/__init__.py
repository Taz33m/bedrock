"""
Bedrock - Deterministic Code Intelligence Platform

A fast, deterministic code analysis platform that understands large codebases
structurally without relying on LLMs.
"""

from .core import CodeGraph, index_codebase, load_graph, save_graph
from .query import QueryEngine

__version__ = "0.1.0"
__all__ = [
    "CodeGraph",
    "index_codebase", 
    "load_graph",
    "save_graph",
    "QueryEngine",
]
