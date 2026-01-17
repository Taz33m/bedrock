#!/usr/bin/env python3
"""
Basic usage example for bedrock Python API.
"""

import bedrock
from pathlib import Path

def main():
    # Index a codebase (using the current bedrock project as example)
    project_root = Path(__file__).parent.parent.parent
    core_path = project_root / "core"
    
    if not core_path.exists():
        print(f"Core directory not found: {core_path}")
        return
    
    print(f"Indexing codebase at: {core_path}")
    
    # Index the codebase
    graph = bedrock.index_codebase(str(core_path))
    
    # Get statistics
    stats = graph.stats()
    print("\n📊 Codebase Statistics:")
    print(f"  Files: {stats['file_count']}")
    print(f"  Symbols: {stats['symbol_count']}")
    print(f"  Relationships: {stats['edge_count']}")
    
    # Use the query engine
    from bedrock import QueryEngine
    engine = QueryEngine(graph)
    
    # Find all functions
    print("\n🔍 Finding functions...")
    functions = engine.find_functions()
    print(f"  Found {len(functions)} functions")
    
    # Show first few functions
    for i, func in enumerate(functions[:5]):
        data = func.get("data", {})
        print(f"    {i+1}. {data.get('name', 'unknown')} ({data.get('kind', 'unknown')}) - {data.get('file_path', 'unknown')}:{data.get('line', '?')}")
    
    # Find all public symbols
    print("\n🔍 Finding public symbols...")
    public_symbols = engine.find_public_symbols()
    print(f"  Found {len(public_symbols)} public symbols")
    
    # Search for specific patterns
    print("\n🔍 Searching for 'index'...")
    index_results = engine.search("index")
    print(f"  Found {len(index_results)} results containing 'index'")
    
    # Save the graph for later use
    output_path = project_root / "bedrock_graph.json"
    print(f"\n💾 Saving graph to: {output_path}")
    graph.save(str(output_path))
    
    print("\n✅ Example completed successfully!")

if __name__ == "__main__":
    main()
