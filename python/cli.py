#!/usr/bin/env python3
"""
Bedrock CLI - Command line interface for the bedrock code intelligence platform
"""

import argparse
import json
import sys
from pathlib import Path

from src.bedrock.core import index_codebase, load_graph, save_graph


def main():
    parser = argparse.ArgumentParser(
        description="Bedrock - Code intelligence platform",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  # Index a directory and save to JSON
  bedrock index /path/to/project --output project.json
  
  # Index with custom patterns
  bedrock index /path/to/project --include "*.rs" "*.py" --exclude "test_*"
  
  # Query an existing graph
  bedrock query project.json "fn"
  bedrock query project.json "count functions"
  
  # Convert between formats
  bedrock convert project.json --format dot --output project.dot
        """
    )
    
    subparsers = parser.add_subparsers(dest='command', help='Available commands')
    
    # Index command
    index_parser = subparsers.add_parser('index', help='Index a directory')
    index_parser.add_argument('path', help='Directory to index')
    index_parser.add_argument('-o', '--output', default='bedrock_output.json', 
                             help='Output JSON file (default: bedrock_output.json)')
    index_parser.add_argument('--include', nargs='*', help='File patterns to include')
    index_parser.add_argument('--exclude', nargs='*', help='File patterns to exclude')
    index_parser.add_argument('--verbose', '-v', action='store_true', help='Verbose output')
    
    # Query command
    query_parser = subparsers.add_parser('query', help='Query a graph file')
    query_parser.add_argument('graph_file', help='JSON graph file to query')
    query_parser.add_argument('query', help='Query string')
    query_parser.add_argument('--format', choices=['json', 'table'], default='table',
                            help='Output format (default: table)')
    
    # Info command
    info_parser = subparsers.add_parser('info', help='Show information about a graph')
    info_parser.add_argument('graph_file', help='JSON graph file')
    
    # Convert command
    convert_parser = subparsers.add_parser('convert', help='Convert between formats')
    convert_parser.add_argument('input_file', help='Input JSON graph file')
    convert_parser.add_argument('-f', '--format', choices=['dot', 'graphml', 'gexf'], 
                               required=True, help='Output format')
    convert_parser.add_argument('-o', '--output', required=True, help='Output file')
    
    # Server command
    server_parser = subparsers.add_parser('server', help='Start API server')
    server_parser.add_argument('--host', default='0.0.0.0', help='Host (default: 0.0.0.0)')
    server_parser.add_argument('--port', type=int, default=8000, help='Port (default: 8000)')
    server_parser.add_argument('--reload', action='store_true', help='Enable auto-reload')
    
    args = parser.parse_args()
    
    if not args.command:
        parser.print_help()
        sys.exit(1)
    
    try:
        if args.command == 'index':
            cmd_index(args)
        elif args.command == 'query':
            cmd_query(args)
        elif args.command == 'info':
            cmd_info(args)
        elif args.command == 'convert':
            cmd_convert(args)
        elif args.command == 'server':
            cmd_server(args)
    except Exception as e:
        print(f"Error: {e}", file=sys.stderr)
        sys.exit(1)


def cmd_index(args):
    """Handle index command"""
    path = Path(args.path)
    
    if not path.exists():
        print(f"Error: Path '{path}' does not exist", file=sys.stderr)
        sys.exit(1)
    
    if not path.is_dir():
        print(f"Error: Path '{path}' is not a directory", file=sys.stderr)
        sys.exit(1)
    
    if args.verbose:
        print(f"Indexing directory: {path}")
        if args.include:
            print(f"Include patterns: {args.include}")
        if args.exclude:
            print(f"Exclude patterns: {args.exclude}")
    
    # Index the directory
    graph = index_codebase(
        str(path),
        include_patterns=args.include,
        exclude_patterns=args.exclude
    )
    
    # Get statistics
    stats = graph.stats()
    
    if args.verbose:
        print(f"Found {stats.symbol_count} symbols in {stats.file_count} files")
        print(f"Generated {stats.edge_count} relationships")
    
    # Save to file
    output_path = Path(args.output)
    save_graph(graph, str(output_path))
    
    print(f"✅ Successfully indexed to {output_path}")
    print(f"   Files: {stats.file_count}")
    print(f"   Symbols: {stats.symbol_count}")
    print(f"   Relationships: {stats.edge_count}")


def cmd_query(args):
    """Handle query command"""
    graph_file = Path(args.graph_file)
    
    if not graph_file.exists():
        print(f"Error: Graph file '{graph_file}' does not exist", file=sys.stderr)
        sys.exit(1)
    
    # Load graph
    graph = load_graph(str(graph_file))
    
    # Execute query
    results = graph.query(args.query)
    
    if args.format == 'json':
        output = []
        for result in results:
            if hasattr(result, 'name'):
                output.append({
                    "type": "symbol",
                    "name": result.name,
                    "kind": result.kind,
                    "file_path": result.file_path,
                    "line": result.line
                })
            else:
                output.append({"type": "count", "count": result})
        print(json.dumps(output, indent=2))
    else:
        # Table format
        if not results:
            print("No results found")
            return
        
        print(f"Query: {args.query}")
        print(f"Results: {len(results)}")
        print("-" * 60)
        
        for result in results:
            if hasattr(result, 'name'):
                print(f"{result.kind:10} {result.name:20} {result.file_path:30} {result.line:4}")
            else:
                print(f"{'count':10} {'result':20} {str(result):30} {'':4}")


def cmd_info(args):
    """Handle info command"""
    graph_file = Path(args.graph_file)
    
    if not graph_file.exists():
        print(f"Error: Graph file '{graph_file}' does not exist", file=sys.stderr)
        sys.exit(1)
    
    # Load graph
    graph = load_graph(str(graph_file))
    stats = graph.stats()
    
    print(f"Graph: {graph_file}")
    print(f"Files: {stats.file_count}")
    print(f"Symbols: {stats.symbol_count}")
    print(f"Relationships: {stats.edge_count}")
    
    # Show symbol breakdown
    symbol_types = {}
    for symbol in graph.symbols:
        symbol_types[symbol.kind] = symbol_types.get(symbol.kind, 0) + 1
    
    print("\nSymbol types:")
    for kind, count in sorted(symbol_types.items()):
        print(f"  {kind}: {count}")
    
    # Show relationship breakdown
    rel_types = {}
    for rel in graph.relationships:
        rel_types[rel.kind] = rel_types.get(rel.kind, 0) + 1
    
    print("\nRelationship types:")
    for kind, count in sorted(rel_types.items()):
        print(f"  {kind}: {count}")


def cmd_convert(args):
    """Handle convert command"""
    input_file = Path(args.input_file)
    
    if not input_file.exists():
        print(f"Error: Input file '{input_file}' does not exist", file=sys.stderr)
        sys.exit(1)
    
    # Load graph
    graph = load_graph(str(input_file))
    
    # Convert based on format
    if args.format == 'dot':
        output = graph_to_dot(graph)
    elif args.format == 'graphml':
        output = graph_to_graphml(graph)
    elif args.format == 'gexf':
        output = graph_to_gexf(graph)
    else:
        print(f"Error: Unsupported format '{args.format}'", file=sys.stderr)
        sys.exit(1)
    
    # Save output
    output_path = Path(args.output)
    with open(output_path, 'w') as f:
        f.write(output)
    
    print(f"✅ Converted to {output_path}")


def cmd_server(args):
    """Handle server command"""
    try:
        import uvicorn
        from src.bedrock.api import app
        
        print(f"🚀 Starting Bedrock API server")
        print(f"   Host: {args.host}")
        print(f"   Port: {args.port}")
        print(f"   UI: http://{args.host}:{args.port}/ui")
        print(f"   API: http://{args.host}:{args.port}/docs")
        
        uvicorn.run(
            app,
            host=args.host,
            port=args.port,
            reload=args.reload
        )
    except ImportError:
        print("Error: uvicorn not installed. Install with: pip install uvicorn fastapi", file=sys.stderr)
        sys.exit(1)


def graph_to_dot(graph):
    """Convert graph to DOT format"""
    lines = ["digraph bedrock {"]
    lines.append("  rankdir=TB;")
    lines.append("  node [shape=box, style=rounded];")
    
    # Add nodes
    for i, symbol in enumerate(graph.symbols):
        label = f"{symbol.name}\\n({symbol.kind})"
        lines.append(f'  {i} [label="{label}"];')
    
    # Add edges
    for rel in graph.relationships:
        lines.append(f'  {rel.source} -> {rel.target} [label="{rel.kind}"];')
    
    lines.append("}")
    return "\n".join(lines)


def graph_to_graphml(graph):
    """Convert graph to GraphML format"""
    lines = ['<?xml version="1.0" encoding="UTF-8"?>']
    lines.append('<graphml xmlns="http://graphml.graphdrawing.org/xmlns">')
    lines.append('  <graph id="G" edgedefault="directed">')
    
    # Add nodes
    for i, symbol in enumerate(graph.symbols):
        lines.append(f'    <node id="{i}">')
        lines.append(f'      <data key="name">{symbol.name}</data>')
        lines.append(f'      <data key="kind">{symbol.kind}</data>')
        lines.append(f'      <data key="file">{symbol.file_path}</data>')
        lines.append(f'      <data key="line">{symbol.line}</data>')
        lines.append('    </node>')
    
    # Add edges
    for rel in graph.relationships:
        lines.append(f'    <edge source="{rel.source}" target="{rel.target}">')
        lines.append(f'      <data key="type">{rel.kind}</data>')
        lines.append('    </edge>')
    
    lines.append('  </graph>')
    lines.append('</graphml>')
    return "\n".join(lines)


def graph_to_gexf(graph):
    """Convert graph to GEXF format"""
    lines = ['<?xml version="1.0" encoding="UTF-8"?>']
    lines.append('<gexf xmlns="http://www.gexf.net/1.2draft">')
    lines.append('  <graph mode="static" defaultedgetype="directed">')
    
    # Add nodes
    lines.append('    <nodes>')
    for i, symbol in enumerate(graph.symbols):
        lines.append(f'      <node id="{i}" label="{symbol.name}"/>')
    lines.append('    </nodes>')
    
    # Add edges
    lines.append('    <edges>')
    edge_id = 0
    for rel in graph.relationships:
        lines.append(f'      <edge id="{edge_id}" source="{rel.source}" target="{rel.target}" label="{rel.kind}"/>')
        edge_id += 1
    lines.append('    </edges>')
    
    lines.append('  </graph>')
    lines.append('</gexf>')
    return "\n".join(lines)


if __name__ == '__main__':
    main()
