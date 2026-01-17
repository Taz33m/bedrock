//! Source code parsing using tree-sitter

use crate::graph::CodeGraph;
use crate::types::{self, Visibility, Span, Position, SymbolKind, FileInfo, Symbol};
use anyhow::{anyhow, Context, Result};
use std::collections::HashMap;
use tree_sitter::{Language as TreeSitterLanguage, Parser, Tree};

// Get tree-sitter languages from their respective crates
fn get_rust_language() -> TreeSitterLanguage {
    tree_sitter_rust::language()
}

fn get_python_language() -> TreeSitterLanguage {
    tree_sitter_python::language()
}

fn get_typescript_language() -> TreeSitterLanguage {
    tree_sitter_typescript::language_typescript()
}

/// Source code parser
pub struct SourceParser {
    parsers: HashMap<types::Language, Parser>,
}

impl SourceParser {
    /// Create a new parser with support for all languages
    pub fn new() -> Result<Self> {
        let mut parsers = HashMap::new();
        
        // Initialize Rust parser
        let mut rust_parser = Parser::new();
        rust_parser.set_language(get_rust_language())
            .map_err(|_| anyhow!("Failed to load Rust grammar"))?;
        parsers.insert(types::Language::Rust, rust_parser);

        // Initialize Python parser
        let mut python_parser = Parser::new();
        python_parser.set_language(get_python_language())
            .map_err(|_| anyhow!("Failed to load Python grammar"))?;
        parsers.insert(types::Language::Python, python_parser);

        // Initialize TypeScript parser
        let mut ts_parser = Parser::new();
        ts_parser.set_language(get_typescript_language())
            .map_err(|_| anyhow!("Failed to load TypeScript grammar"))?;
        parsers.insert(types::Language::TypeScript, ts_parser);
        
        Ok(Self { parsers })
    }
    
    /// Parse a file and extract symbols
    pub fn parse_file(&mut self, file_info: &FileInfo, graph: &mut CodeGraph) -> Result<Vec<Symbol>> {
        let parser = self.parsers.get_mut(&file_info.language)
            .ok_or_else(|| anyhow!("No parser for language: {:?}", file_info.language))?;
        
        let source_code = std::fs::read_to_string(&file_info.path)
            .with_context(|| format!("Failed to read file: {}", file_info.path.display()))?;
        
        let tree = parser.parse(&source_code, None)
            .ok_or_else(|| anyhow!("Failed to parse file: {}", file_info.path.display()))?;
        
        match file_info.language {
            types::Language::Rust => self.extract_rust_symbols(&tree, file_info, graph, &source_code),
            types::Language::Python => self.extract_python_symbols(&tree, file_info, graph, &source_code),
            types::Language::TypeScript => self.extract_typescript_symbols(&tree, file_info, graph, &source_code),
            _ => Ok(Vec::new()),
        }
    }
    
    /// Extract symbols from Rust code
    fn extract_rust_symbols(&self, tree: &Tree, file_info: &FileInfo, graph: &mut CodeGraph, source_code: &str) -> Result<Vec<Symbol>> {
        let mut symbols = Vec::new();
        let root_node = tree.root_node();

        // Walk the tree and extract symbols
        self.walk_tree(&root_node, |node| {
            match node.kind() {
                "function_item" => {
                    if let Some(name_node) = node.child_by_field_name("name") {
                        let symbol = Symbol {
                            id: graph.next_entity_id(),
                            name: self.node_text(&name_node, source_code),
                            kind: SymbolKind::Function,
                            visibility: self.extract_visibility(node),
                            file_id: file_info.id,
                            span: self.node_to_span(node),
                            signature: Some(self.extract_signature(node, source_code)),
                        };
                        symbols.push(symbol);
                    }
                }
                "struct_item" => {
                    if let Some(name_node) = node.child_by_field_name("name") {
                        let symbol = Symbol {
                            id: graph.next_entity_id(),
                            name: self.node_text(&name_node, source_code),
                            kind: SymbolKind::Struct,
                            visibility: self.extract_visibility(node),
                            file_id: file_info.id,
                            span: self.node_to_span(node),
                            signature: None,
                        };
                        symbols.push(symbol);
                    }
                }
                "enum_item" => {
                    if let Some(name_node) = node.child_by_field_name("name") {
                        let symbol = Symbol {
                            id: graph.next_entity_id(),
                            name: self.node_text(&name_node, source_code),
                            kind: SymbolKind::Enum,
                            visibility: self.extract_visibility(node),
                            file_id: file_info.id,
                            span: self.node_to_span(node),
                            signature: None,
                        };
                        symbols.push(symbol);
                    }
                }
                "impl_item" => {
                    // Extract methods from impl blocks
                    // For now, just note the impl exists
                }
                _ => {}
            }
        });

        Ok(symbols)
    }
    
    /// Extract symbols from Python code
    fn extract_python_symbols(&self, tree: &Tree, file_info: &FileInfo, graph: &mut CodeGraph, source_code: &str) -> Result<Vec<Symbol>> {
        let mut symbols = Vec::new();
        let root_node = tree.root_node();
        
        // Simple extraction for Python functions and classes
        self.walk_tree(&root_node, |node| {
            match node.kind() {
                "function_definition" => {
                    if let Some(name_node) = node.child_by_field_name("name") {
                        let symbol = Symbol {
                            id: graph.next_entity_id(),
                            name: self.node_text(&name_node, source_code),
                            kind: SymbolKind::Function,
                            visibility: Visibility::Public, // Python doesn't have explicit visibility
                            file_id: file_info.id,
                            span: self.node_to_span(node),
                            signature: Some(self.extract_signature(node, source_code)),
                        };
                        symbols.push(symbol);
                    }
                }
                "class_definition" => {
                    if let Some(name_node) = node.child_by_field_name("name") {
                        let symbol = Symbol {
                            id: graph.next_entity_id(),
                            name: self.node_text(&name_node, source_code),
                            kind: SymbolKind::Class,
                            visibility: Visibility::Public,
                            file_id: file_info.id,
                            span: self.node_to_span(node),
                            signature: None,
                        };
                        symbols.push(symbol);
                    }
                }
                _ => {}
            }
        });
        
        Ok(symbols)
    }
    
    /// Extract symbols from TypeScript code
    fn extract_typescript_symbols(&self, tree: &Tree, file_info: &FileInfo, graph: &mut CodeGraph, source_code: &str) -> Result<Vec<Symbol>> {
        let mut symbols = Vec::new();
        let root_node = tree.root_node();
        
        // Walk the AST and extract symbols
        self.walk_tree(&root_node, |node| {
            match node.kind() {
                "function_declaration" | "function_statement" => {
                    if let Some(name_node) = node.child_by_field_name("name") {
                        let symbol = Symbol {
                            id: graph.next_entity_id(),
                            name: self.node_text(&name_node, source_code),
                            kind: SymbolKind::Function,
                            visibility: Visibility::Public,
                            file_id: file_info.id,
                            span: self.node_to_span(node),
                            signature: Some(self.extract_signature(node, source_code)),
                        };
                        symbols.push(symbol);
                    }
                }
                "class_declaration" => {
                    if let Some(name_node) = node.child_by_field_name("name") {
                        let symbol = Symbol {
                            id: graph.next_entity_id(),
                            name: self.node_text(&name_node, source_code),
                            kind: SymbolKind::Class,
                            visibility: Visibility::Public,
                            file_id: file_info.id,
                            span: self.node_to_span(node),
                            signature: None,
                        };
                        symbols.push(symbol);
                    }
                }
                "interface_declaration" => {
                    if let Some(name_node) = node.child_by_field_name("name") {
                        let symbol = Symbol {
                            id: graph.next_entity_id(),
                            name: self.node_text(&name_node, source_code),
                            kind: SymbolKind::Interface,
                            visibility: Visibility::Public,
                            file_id: file_info.id,
                            span: self.node_to_span(node),
                            signature: None,
                        };
                        symbols.push(symbol);
                    }
                }
                _ => {}
            }
        });
        
        Ok(symbols)
    }
    
    /// Walk tree-sitter tree recursively
    fn walk_tree<F>(&self, node: &tree_sitter::Node, mut callback: F)
    where
        F: FnMut(&tree_sitter::Node),
    {
        fn walk_recursive<F: FnMut(&tree_sitter::Node)>(node: &tree_sitter::Node, callback: &mut F) {
            callback(node);
            let mut walk = node.walk();
            for child in node.children(&mut walk) {
                walk_recursive(&child, callback);
            }
        }

        walk_recursive(node, &mut callback);
    }
    
    /// Extract visibility from node (Rust-specific)
    fn extract_visibility(&self, node: &tree_sitter::Node) -> Visibility {
        // Look for pub keyword
        for child in node.children(&mut node.walk()) {
            if child.kind() == "visibility_modifier" {
                return Visibility::Public;
            }
        }
        Visibility::Private
    }
    
    /// Convert tree-sitter node to span
    fn node_to_span(&self, node: &tree_sitter::Node) -> Span {
        Span {
            start: Position {
                line: node.start_position().row as u32,
                column: node.start_position().column as u32,
            },
            end: Position {
                line: node.end_position().row as u32,
                column: node.end_position().column as u32,
            },
        }
    }
    
    /// Extract text content from node
    fn node_text(&self, node: &tree_sitter::Node, source_code: &str) -> String {
        source_code[node.byte_range()].to_string()
    }
    
    /// Extract function signature
    fn extract_signature(&self, node: &tree_sitter::Node, source_code: &str) -> String {
        // Simple signature extraction - take the text of the function declaration
        source_code[node.byte_range()].to_string()
    }
}

impl Default for SourceParser {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| {
            eprintln!("Warning: Failed to initialize some parsers");
            Self { parsers: HashMap::new() }
        })
    }
}
