"""
Bedrock API Server
FastAPI server for bedrock code intelligence platform
"""

from fastapi import FastAPI, HTTPException, UploadFile, File
from fastapi.staticfiles import StaticFiles
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import FileResponse, JSONResponse
from pydantic import BaseModel
from typing import List, Optional, Dict, Any
import os
import tempfile
import json
import shutil
from pathlib import Path

from .core import CodeGraph, index_codebase, load_graph, save_graph


app = FastAPI(
    title="Bedrock API",
    description="Code intelligence platform API",
    version="0.1.0"
)

# CORS middleware
app.add_middleware(
    CORSMiddleware,
    allow_origins=["http://localhost:5173", "http://localhost:8000"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Serve static files (UI)
app.mount("/ui", StaticFiles(directory="../ui", html=True), name="ui")


class IndexRequest(BaseModel):
    path: str
    include_patterns: Optional[List[str]] = None
    exclude_patterns: Optional[List[str]] = None


class IndexResponse(BaseModel):
    success: bool
    message: str
    stats: Optional[Dict[str, Any]] = None
    graph_data: Optional[Dict[str, Any]] = None


class QueryRequest(BaseModel):
    query: str
    graph_data: Dict[str, Any]


class QueryResponse(BaseModel):
    success: bool
    results: List[Dict[str, Any]]
    message: Optional[str] = None


@app.get("/")
async def root():
    """Serve the UI"""
    return FileResponse("../ui/dist/index.html")


@app.get("/health")
async def health_check():
    """Health check endpoint"""
    return {"status": "healthy", "service": "bedrock-api"}


@app.post("/api/index", response_model=IndexResponse)
async def index_directory(request: IndexRequest):
    """Index a directory and return graph data"""
    try:
        if not os.path.exists(request.path):
            raise HTTPException(status_code=404, detail=f"Path not found: {request.path}")
        
        if not os.path.isdir(request.path):
            raise HTTPException(status_code=400, detail=f"Path is not a directory: {request.path}")
        
        # Index the directory
        graph = index_codebase(
            request.path,
            include_patterns=request.include_patterns,
            exclude_patterns=request.exclude_patterns
        )
        
        # Get statistics
        stats = graph.stats()
        
        # Convert to JSON-serializable format
        graph_data = {
            "symbols": [
                {
                    "name": symbol.name,
                    "kind": symbol.kind,
                    "visibility": symbol.visibility,
                    "file_path": symbol.file_path,
                    "line": symbol.line
                }
                for symbol in graph.symbols
            ],
            "edges": [
                {
                    "source": str(edge.source),
                    "target": str(edge.target),
                    "kind": edge.kind
                }
                for edge in graph.relationships
            ]
        }
        
        return IndexResponse(
            success=True,
            message=f"Successfully indexed {stats.symbol_count} symbols from {stats.file_count} files",
            stats={
                "file_count": stats.file_count,
                "symbol_count": stats.symbol_count,
                "edge_count": stats.edge_count
            },
            graph_data=graph_data
        )
        
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Indexing failed: {str(e)}")


@app.post("/api/upload", response_model=IndexResponse)
async def upload_and_index(file: UploadFile = File(...)):
    """Upload a source file and index it"""
    try:
        # Create temporary directory
        with tempfile.TemporaryDirectory() as temp_dir:
            # Save uploaded file
            file_path = os.path.join(temp_dir, file.filename)
            with open(file_path, "wb") as buffer:
                shutil.copyfileobj(file.file, buffer)
            
            # Index the temporary directory
            graph = index_codebase(temp_dir)
            
            # Get statistics
            stats = graph.stats()
            
            # Convert to JSON-serializable format
            graph_data = {
                "symbols": [
                    {
                        "name": symbol.name,
                        "kind": symbol.kind,
                        "visibility": symbol.visibility,
                        "file_path": symbol.file_path,
                        "line": symbol.line
                    }
                    for symbol in graph.symbols
                ],
                "edges": [
                    {
                        "source": str(edge.source),
                        "target": str(edge.target),
                        "kind": edge.kind
                    }
                    for edge in graph.relationships
                ]
            }
            
            return IndexResponse(
                success=True,
                message=f"Successfully indexed {stats.symbol_count} symbols from uploaded file",
                stats={
                    "file_count": stats.file_count,
                    "symbol_count": stats.symbol_count,
                    "edge_count": stats.edge_count
                },
                graph_data=graph_data
            )
            
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Upload/indexing failed: {str(e)}")


@app.post("/api/query", response_model=QueryResponse)
async def execute_query(request: QueryRequest):
    """Execute a query on graph data"""
    try:
        # Create temporary graph from data
        graph = CodeGraph()
        
        # Add symbols
        for symbol_data in request.graph_data.get("symbols", []):
            graph.add_symbol(
                name=symbol_data["name"],
                kind=symbol_data["kind"],
                visibility=symbol_data["visibility"],
                file_path=symbol_data["file_path"],
                line=symbol_data["line"]
            )
        
        # Add relationships
        for edge_data in request.graph_data.get("edges", []):
            graph.add_relationship(
                source=edge_data["source"],
                target=edge_data["target"],
                kind=edge_data["kind"]
            )
        
        # Execute query
        results = graph.query(request.query)
        
        # Convert results to JSON-serializable format
        json_results = []
        for result in results:
            if hasattr(result, 'name'):  # Symbol result
                json_results.append({
                    "type": "symbol",
                    "data": {
                        "name": result.name,
                        "kind": result.kind,
                        "visibility": result.visibility,
                        "file_path": result.file_path,
                        "line": result.line
                    }
                })
            else:  # Count result
                json_results.append({
                    "type": "count",
                    "data": {"count": result}
                })
        
        return QueryResponse(
            success=True,
            results=json_results,
            message=f"Found {len(json_results)} results"
        )
        
    except Exception as e:
        return QueryResponse(
            success=False,
            results=[],
            message=f"Query failed: {str(e)}"
        )


@app.get("/api/supported-languages")
async def get_supported_languages():
    """Get list of supported programming languages"""
    return {
        "languages": [
            {"extension": "rs", "name": "Rust", "supported": True},
            {"extension": "py", "name": "Python", "supported": True},
            {"extension": "ts", "name": "TypeScript", "supported": True},
            {"extension": "js", "name": "JavaScript", "supported": True},
            {"extension": "java", "name": "Java", "supported": True},
            {"extension": "cpp", "name": "C++", "supported": True},
            {"extension": "c", "name": "C", "supported": True},
            {"extension": "go", "name": "Go", "supported": True}
        ]
    }


@app.get("/api/sample-data")
async def get_sample_data():
    """Get sample graph data for testing"""
    # Return embedded bedrock data
    return {
        "symbols": [
            {"name": "SymbolResolver", "kind": "struct", "visibility": "public", "file_path": "src/symbol.rs", "line": 9},
            {"name": "build_maps", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 26},
            {"name": "find_references", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 105},
            {"name": "CodeGraph", "kind": "struct", "visibility": "public", "file_path": "src/graph.rs", "line": 1},
            {"name": "add_entity", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 44},
            {"name": "Indexer", "kind": "struct", "visibility": "public", "file_path": "src/indexer.rs", "line": 1},
            {"name": "index_directory", "kind": "function", "visibility": "public", "file_path": "src/indexer.rs", "line": 32},
            {"name": "Parser", "kind": "struct", "visibility": "public", "file_path": "src/parser.rs", "line": 1},
            {"name": "parse_file", "kind": "function", "visibility": "public", "file_path": "src/parser.rs", "line": 49},
            {"name": "QueryEngine", "kind": "struct", "visibility": "public", "file_path": "src/query.rs", "line": 1},
            {"name": "execute", "kind": "function", "visibility": "public", "file_path": "src/query.rs", "line": 18},
            {"name": "parse_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 25},
            {"name": "parse_function_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 35},
            {"name": "parse_count_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 45},
            {"name": "parse_path_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 55},
            {"name": "main", "kind": "function", "visibility": "public", "file_path": "src/main.rs", "line": 1},
            {"name": "parse_args", "kind": "function", "visibility": "private", "file_path": "src/main.rs", "line": 15},
            {"name": "Config", "kind": "struct", "visibility": "public", "file_path": "src/config.rs", "line": 1},
            {"name": "process_data", "kind": "function", "visibility": "public", "file_path": "src/processor.rs", "line": 5},
            {"name": "DataHandler", "kind": "class", "visibility": "public", "file_path": "src/handler.py", "line": 1},
            {"name": "handle", "kind": "function", "visibility": "public", "file_path": "src/handler.py", "line": 10}
        ],
        "edges": [
            {"source": "0", "target": "1", "kind": "contains"},
            {"source": "0", "target": "2", "kind": "contains"},
            {"source": "3", "target": "4", "kind": "contains"},
            {"source": "5", "target": "6", "kind": "contains"},
            {"source": "7", "target": "8", "kind": "contains"},
            {"source": "9", "target": "10", "kind": "contains"},
            {"source": "11", "target": "12", "kind": "contains"},
            {"source": "11", "target": "13", "kind": "contains"},
            {"source": "11", "target": "14", "kind": "contains"},
            {"source": "11", "target": "15", "kind": "contains"},
            {"source": "16", "target": "17", "kind": "calls"},
            {"source": "16", "target": "18", "kind": "references"},
            {"source": "16", "target": "19", "kind": "calls"},
            {"source": "19", "target": "20", "kind": "references"},
            {"source": "20", "target": "21", "kind": "contains"},
            {"source": "12", "target": "13", "kind": "calls"},
            {"source": "12", "target": "14", "kind": "calls"},
            {"source": "12", "target": "15", "kind": "calls"},
            {"source": "13", "target": "22", "kind": "calls"},
            {"source": "14", "target": "23", "kind": "calls"},
            {"source": "15", "target": "24", "kind": "calls"},
            {"source": "22", "target": "25", "kind": "calls"},
            {"source": "23", "target": "26", "kind": "calls"},
            {"source": "24", "target": "27", "kind": "calls"},
            {"source": "25", "target": "28", "kind": "calls"},
            {"source": "26", "target": "29", "kind": "calls"},
            {"source": "27", "target": "30", "kind": "calls"},
            {"source": "28", "target": "31", "kind": "calls"},
            {"source": "29", "target": "32", "kind": "calls"},
            {"source": "30", "target": "33", "kind": "calls"},
            {"source": "31", "target": "34", "kind": "calls"},
            {"source": "32", "target": "35", "kind": "calls"},
            {"source": "33", "target": "36", "kind": "calls"},
            {"source": "34", "target": "37", "kind": "calls"},
            {"source": "35", "target": "38", "kind": "calls"}
        ]
    }


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8000, reload=True)
