//! Query engine for structural and graph-based queries

use crate::graph::{CodeGraph, Entity};
use crate::types::*;
use anyhow::Result;
use std::collections::HashMap;

/// Query engine for executing queries against the code graph
pub struct QueryEngine<'a> {
    graph: &'a CodeGraph,
}

/// Query result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QueryResult {
    pub entity_id: EntityId,
    pub data: ResultData,
}

/// Different types of query results
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum ResultData {
    Symbol(SymbolInfo),
    File(FileInfo),
    Path(Vec<EntityId>),
    Count(usize),
    Custom(HashMap<String, String>),
}

/// Symbol information for query results
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SymbolInfo {
    pub name: String,
    pub kind: SymbolKind,
    pub file_path: String,
    pub visibility: Visibility,
    pub line: u32,
}

impl<'a> QueryEngine<'a> {
    /// Create a new query engine
    pub fn new(graph: &'a CodeGraph) -> Self {
        Self { graph }
    }
    
    /// Execute a query string
    pub fn execute(&self, query: &str) -> Result<Vec<QueryResult>> {
        let parsed_query = self.parse_query(query)?;
        self.execute_parsed_query(&parsed_query)
    }
    
    /// Parse a query string into a structured query
    fn parse_query(&self, query: &str) -> Result<ParsedQuery> {
        let query = query.trim();

        // Simple pattern matching for common query types
        if query == "fn" || query.starts_with("fn ") {
            self.parse_function_query(query)
        } else if query == "struct" || query.starts_with("struct ") {
            self.parse_struct_query(query)
        } else if query == "class" || query.starts_with("class ") {
            self.parse_class_query(query)
        } else if query.contains("->") {
            self.parse_path_query(query)
        } else if query.starts_with("count ") {
            self.parse_count_query(query)
        } else {
            // Default to symbol name search
            Ok(ParsedQuery::SymbolSearch {
                name: query.to_string(),
                kind: None,
            })
        }
    }
    
    /// Parse function queries like "fn modifies(State)"
    fn parse_function_query(&self, query: &str) -> Result<ParsedQuery> {
        // Handle "fn" alone - return all functions
        if query == "fn" {
            return Ok(ParsedQuery::SymbolSearch {
                name: String::new(), // Empty name matches all
                kind: Some(SymbolKind::Function),
            });
        }

        // Simple parsing - in a real implementation this would be more sophisticated
        let after_fn = query.strip_prefix("fn ").unwrap_or(query);
        let parts: Vec<&str> = after_fn.split_whitespace().collect();

        if parts.len() >= 2 {
            let name = parts[0].to_string();
            let constraint = parts[1].trim_matches('(').trim_matches(')');

            Ok(ParsedQuery::FunctionQuery {
                name,
                constraint: constraint.to_string(),
            })
        } else {
            Ok(ParsedQuery::SymbolSearch {
                name: after_fn.to_string(),
                kind: Some(SymbolKind::Function),
            })
        }
    }
    
    /// Parse struct queries
    fn parse_struct_query(&self, query: &str) -> Result<ParsedQuery> {
        if query == "struct" {
            return Ok(ParsedQuery::SymbolSearch {
                name: String::new(),
                kind: Some(SymbolKind::Struct),
            });
        }
        let name = query.strip_prefix("struct ").unwrap_or(query).trim();
        Ok(ParsedQuery::SymbolSearch {
            name: name.to_string(),
            kind: Some(SymbolKind::Struct),
        })
    }

    /// Parse class queries
    fn parse_class_query(&self, query: &str) -> Result<ParsedQuery> {
        if query == "class" {
            return Ok(ParsedQuery::SymbolSearch {
                name: String::new(),
                kind: Some(SymbolKind::Class),
            });
        }
        let name = query.strip_prefix("class ").unwrap_or(query).trim();
        Ok(ParsedQuery::SymbolSearch {
            name: name.to_string(),
            kind: Some(SymbolKind::Class),
        })
    }
    
    /// Parse path queries like "A -> B -> C"
    fn parse_path_query(&self, query: &str) -> Result<ParsedQuery> {
        let parts: Vec<String> = query.split("->")
            .map(|s| s.trim().to_string())
            .collect();
        
        Ok(ParsedQuery::PathQuery { symbols: parts })
    }
    
    /// Parse count queries
    fn parse_count_query(&self, query: &str) -> Result<ParsedQuery> {
        let pattern = query.strip_prefix("count ").unwrap_or(query).trim();
        Ok(ParsedQuery::CountQuery {
            pattern: pattern.to_string(),
        })
    }
    
    /// Execute a parsed query
    fn execute_parsed_query(&self, query: &ParsedQuery) -> Result<Vec<QueryResult>> {
        match query {
            ParsedQuery::SymbolSearch { name, kind } => {
                self.search_symbols(name, *kind)
            }
            ParsedQuery::FunctionQuery { name, constraint } => {
                self.search_functions_with_constraint(name, constraint)
            }
            ParsedQuery::PathQuery { symbols } => {
                self.find_call_paths(symbols)
            }
            ParsedQuery::CountQuery { pattern } => {
                self.count_pattern(pattern)
            }
        }
    }
    
    /// Search for symbols by name and optional kind
    fn search_symbols(&self, name: &str, kind: Option<SymbolKind>) -> Result<Vec<QueryResult>> {
        let mut results = Vec::new();
        
        for (symbol_id, symbol) in self.graph.symbols() {
            let name_matches = symbol.name.contains(name);
            let kind_matches = kind.map_or(true, |k| symbol.kind == k);
            
            if name_matches && kind_matches {
                if let Some(file_info) = self.graph.get_entity(symbol.file_id) {
                    if let Entity::File(file) = file_info {
                        let symbol_info = SymbolInfo {
                            name: symbol.name.clone(),
                            kind: symbol.kind,
                            file_path: file.path.to_string_lossy().to_string(),
                            visibility: symbol.visibility,
                            line: symbol.span.start.line,
                        };
                        
                        results.push(QueryResult {
                            entity_id: *symbol_id,
                            data: ResultData::Symbol(symbol_info),
                        });
                    }
                }
            }
        }
        
        Ok(results)
    }
    
    /// Search for functions with specific constraints
    fn search_functions_with_constraint(&self, name: &str, constraint: &str) -> Result<Vec<QueryResult>> {
        let mut results = Vec::new();
        
        for (symbol_id, symbol) in self.graph.symbols() {
            if symbol.kind == SymbolKind::Function && symbol.name.contains(name) {
                // Simple constraint checking - in a real implementation this would be more sophisticated
                let constraint_matches = match constraint {
                    "public" => symbol.visibility == Visibility::Public,
                    "private" => symbol.visibility == Visibility::Private,
                    _ => true, // For now, accept all other constraints
                };
                
                if constraint_matches {
                    if let Some(file_info) = self.graph.get_entity(symbol.file_id) {
                        if let Entity::File(file) = file_info {
                            let symbol_info = SymbolInfo {
                                name: symbol.name.clone(),
                                kind: symbol.kind,
                                file_path: file.path.to_string_lossy().to_string(),
                                visibility: symbol.visibility,
                                line: symbol.span.start.line,
                            };
                            
                            results.push(QueryResult {
                                entity_id: *symbol_id,
                                data: ResultData::Symbol(symbol_info),
                            });
                        }
                    }
                }
            }
        }
        
        Ok(results)
    }
    
    /// Find call paths between symbols
    fn find_call_paths(&self, symbols: &[String]) -> Result<Vec<QueryResult>> {
        // Simplified implementation - find direct calls between symbols
        let mut results = Vec::new();
        
        if symbols.len() >= 2 {
            let from_symbol = &symbols[0];
            let to_symbol = &symbols[1];
            
            // Find symbols matching the names
            let from_matches: Vec<_> = self.graph.find_symbols_by_name(from_symbol)
                .into_iter()
                .map(|s| s.id)
                .collect();
            
            let to_matches: Vec<_> = self.graph.find_symbols_by_name(to_symbol)
                .into_iter()
                .map(|s| s.id)
                .collect();
            
            // Check for direct calls
            for from_id in &from_matches {
                for (target_id, edge_kind) in self.graph.outgoing_edges(*from_id) {
                    if edge_kind == EdgeKind::Calls && to_matches.contains(&target_id) {
                        results.push(QueryResult {
                            entity_id: *from_id,
                            data: ResultData::Path(vec![*from_id, target_id]),
                        });
                    }
                }
            }
        }
        
        Ok(results)
    }
    
    /// Count patterns in the codebase
    fn count_pattern(&self, pattern: &str) -> Result<Vec<QueryResult>> {
        let count = match pattern {
            "functions" => self.graph.symbols()
                .filter(|(_, s)| s.kind == SymbolKind::Function)
                .count(),
            "structs" => self.graph.symbols()
                .filter(|(_, s)| s.kind == SymbolKind::Struct)
                .count(),
            "classes" => self.graph.symbols()
                .filter(|(_, s)| s.kind == SymbolKind::Class)
                .count(),
            "files" => self.graph.files().count(),
            _ => 0,
        };
        
        Ok(vec![QueryResult {
            entity_id: EntityId::new(0), // Dummy ID for count results
            data: ResultData::Count(count),
        }])
    }
}

/// Parsed query representation
#[derive(Debug, Clone)]
enum ParsedQuery {
    SymbolSearch {
        name: String,
        kind: Option<SymbolKind>,
    },
    FunctionQuery {
        name: String,
        constraint: String,
    },
    PathQuery {
        symbols: Vec<String>,
    },
    CountQuery {
        pattern: String,
    },
}
