//! Bedrock Core - Deterministic Code Intelligence Platform
//! 
//! This module provides the core functionality for parsing, analyzing,
//! and querying codebases in a deterministic, explainable way.

pub mod graph;
pub mod indexer;
pub mod parser;
pub mod query;
pub mod symbol;
pub mod types;

#[cfg(feature = "python")]
pub mod python;

use anyhow::Result;
use std::path::Path;

/// Main entry point for indexing a codebase
pub fn index_codebase<P: AsRef<Path>>(path: P) -> Result<graph::CodeGraph> {
    let mut indexer = indexer::Indexer::new();
    indexer.index_directory(path)?;
    Ok(indexer.into_graph())
}

/// Execute a query against a code graph
pub fn execute_query(graph: &graph::CodeGraph, query: &str) -> Result<Vec<query::QueryResult>> {
    let engine = query::QueryEngine::new(graph);
    engine.execute(query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_basic_indexing() -> Result<()> {
        // Create a temporary directory with test files
        let temp_dir = TempDir::new()?;
        
        // Create a simple Rust file
        let test_file = temp_dir.path().join("test.rs");
        std::fs::write(&test_file, r#"
pub struct TestStruct {
    field: i32,
}

impl TestStruct {
    pub fn new(field: i32) -> Self {
        Self { field }
    }
    
    pub fn get_field(&self) -> i32 {
        self.field
    }
}
        "#)?;
        
        // Index the directory
        let graph = index_codebase(&temp_dir)?;
        
        // Check that we got some results
        let stats = graph.stats();
        assert_eq!(stats.file_count, 1);
        assert!(stats.symbol_count > 0);
        
        Ok(())
    }

    #[test]
    fn test_query_functions() -> Result<()> {
        let temp_dir = TempDir::new()?;
        
        // Create a test file with functions
        let test_file = temp_dir.path().join("test.rs");
        std::fs::write(&test_file, r#"
pub fn function_one() -> i32 { 42 }

pub fn function_two() -> i32 { 
    function_one() 
}

pub struct TestStruct {
    value: i32,
}

impl TestStruct {
    pub fn new(value: i32) -> Self {
        Self { value }
    }
}
        "#)?;
        
        // Index and query
        let graph = index_codebase(&temp_dir)?;
        let results = execute_query(&graph, "fn")?;
        
        assert!(!results.is_empty());
        
        Ok(())
    }

    #[test]
    fn test_symbol_resolution() -> Result<()> {
        let temp_dir = TempDir::new()?;
        
        // Create files with cross-file references
        let file1 = temp_dir.path().join("mod1.rs");
        let file2 = temp_dir.path().join("mod2.rs");
        
        std::fs::write(&file1, r#"
use crate::mod2::TestStruct;

pub fn create_test() -> TestStruct {
    TestStruct::new(42)
}
        "#)?;
        
        std::fs::write(&file2, r#"
pub struct TestStruct {
    value: i32,
}

impl TestStruct {
    pub fn new(value: i32) -> Self {
        Self { value }
    }
}
        "#)?;
        
        let graph = index_codebase(&temp_dir)?;
        let results = execute_query(&graph, "TestStruct")?;
        
        assert!(!results.is_empty());
        
        Ok(())
    }

    #[test]
    fn test_incremental_indexing() -> Result<()> {
        let temp_dir = TempDir::new()?;
        
        // Create initial file
        let file1 = temp_dir.path().join("initial.rs");
        std::fs::write(&file1, "pub fn initial_fn() -> i32 { 42 }")?;
        
        // Index first time
        let graph1 = index_codebase(&temp_dir)?;
        let stats1 = graph1.stats();
        assert_eq!(stats1.file_count, 1);
        assert_eq!(stats1.symbol_count, 1);
        
        // Add another file
        let file2 = temp_dir.path().join("added.rs");
        std::fs::write(&file2, "pub fn added_fn() -> i32 { 84 }")?;
        
        // Index again
        let graph2 = index_codebase(&temp_dir)?;
        let stats2 = graph2.stats();
        assert_eq!(stats2.file_count, 2);
        assert_eq!(stats2.symbol_count, 2);
        
        Ok(())
    }

    #[test]
    fn test_error_handling() {
        // Test indexing non-existent directory
        let result = index_codebase("/nonexistent/path");
        assert!(result.is_err());

        // Note: The query engine accepts any query string as a symbol search
        // so "invalid query syntax" will be treated as a symbol name search
        // and return an empty result, not an error.
    }

    #[test]
    fn test_empty_directory() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let graph = index_codebase(&temp_dir)?;
        let stats = graph.stats();
        assert_eq!(stats.file_count, 0);
        assert_eq!(stats.symbol_count, 0);
        assert_eq!(stats.edge_count, 0);
        Ok(())
    }
}
