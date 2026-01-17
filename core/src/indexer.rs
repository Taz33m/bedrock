//! File system indexing and traversal

use crate::graph::{CodeGraph, Entity};
use crate::parser::SourceParser;
use crate::types::*;
use anyhow::{Context, Result};
use ignore::WalkBuilder;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

/// File system indexer
pub struct Indexer {
    graph: CodeGraph,
    #[allow(dead_code)] // TODO: Implement caching
    cache_dir: Option<PathBuf>,
}

impl Indexer {
    /// Create a new indexer
    pub fn new() -> Self {
        Self {
            graph: CodeGraph::new(),
            cache_dir: None,
        }
    }
    
    /// Create indexer with cache directory
    pub fn with_cache<P: AsRef<Path>>(cache_dir: P) -> Self {
        Self {
            graph: CodeGraph::new(),
            cache_dir: Some(cache_dir.as_ref().to_path_buf()),
        }
    }
    
    /// Index a directory recursively
    pub fn index_directory<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let path = path.as_ref();

        if !path.exists() {
            return Err(anyhow::anyhow!("Path does not exist: {}", path.display()));
        }

        if !path.is_dir() {
            return Err(anyhow::anyhow!("Path is not a directory: {}", path.display()));
        }

        // Walk the directory and collect files
        let files = self.collect_files(path)?;

        // Create parser for symbol extraction
        let mut parser = SourceParser::new()?;

        // Process each file
        for file_path in files {
            // Create file info
            let file_info = self.process_file(&file_path)?;

            // Add file entity to graph
            let _file_id = self.graph.add_entity(Entity::File(file_info.clone()));

            // Parse the file and extract symbols
            if file_info.language != Language::Unknown {
                match parser.parse_file(&file_info, &mut self.graph) {
                    Ok(symbols) => {
                        // Add symbols to graph
                        for symbol in symbols {
                            self.graph.add_entity(Entity::Symbol(symbol));
                        }
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to parse {}: {}", file_path.display(), e);
                    }
                }
            }
        }

        Ok(())
    }
    
    /// Collect all files to index, respecting .gitignore
    fn collect_files(&self, root: &Path) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        
        // Use ignore crate for .gitignore support
        let walker = WalkBuilder::new(root)
            .hidden(true)
            .git_ignore(true)
            .git_exclude(true)
            .build();
        
        for result in walker {
            match result {
                Ok(entry) => {
                    if entry.file_type().map_or(false, |ft| ft.is_file()) {
                        let path = entry.into_path();
                        
                        // Filter by supported languages
                        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                            if Language::from_extension(ext) != Language::Unknown {
                                files.push(path);
                            }
                        }
                    }
                }
                Err(err) => {
                    eprintln!("Warning: Error walking directory: {}", err);
                }
            }
        }
        
        Ok(files)
    }
    
    /// Process a single file and extract metadata
    fn process_file(&mut self, path: &Path) -> Result<FileInfo> {
        let metadata = fs::metadata(path)
            .with_context(|| format!("Failed to read metadata for: {}", path.display()))?;

        let size_bytes = metadata.len();
        let language = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(Language::from_extension)
            .unwrap_or(Language::Unknown);

        let hash = self.compute_file_hash(path)?;

        Ok(FileInfo {
            id: self.graph.next_entity_id(),
            path: path.to_path_buf(),
            language,
            size_bytes,
            hash,
        })
    }
    
    /// Compute SHA-256 hash of file contents
    fn compute_file_hash(&self, path: &Path) -> Result<String> {
        let contents = fs::read(path)
            .with_context(|| format!("Failed to read file: {}", path.display()))?;
        
        let mut hasher = Sha256::new();
        hasher.update(&contents);
        let result = hasher.finalize();
        
        Ok(format!("{:x}", result))
    }
    
    /// Get the current graph
    pub fn graph(&self) -> &CodeGraph {
        &self.graph
    }
    
    /// Consume the indexer and return the graph
    pub fn into_graph(self) -> CodeGraph {
        self.graph
    }
    
    /// Check if a file has changed since last indexing
    pub fn file_changed<P: AsRef<Path>>(&self, path: P) -> Result<bool> {
        let _path = path.as_ref();
        
        // For now, always return true (no caching implemented yet)
        // TODO: Implement proper caching logic
        Ok(true)
    }
    
    /// Incremental update - reindex changed files
    pub fn incremental_update<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        // TODO: Implement incremental indexing
        // For now, just do a full reindex
        self.graph = CodeGraph::new();
        self.index_directory(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;
    
    #[test]
    fn test_file_hashing() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, b"Hello, World!").unwrap();
        
        let indexer = Indexer::new();
        let hash1 = indexer.compute_file_hash(&file_path).unwrap();
        
        // Same content should produce same hash
        let hash2 = indexer.compute_file_hash(&file_path).unwrap();
        assert_eq!(hash1, hash2);
        
        // Different content should produce different hash
        fs::write(&file_path, b"Different content").unwrap();
        let hash3 = indexer.compute_file_hash(&file_path).unwrap();
        assert_ne!(hash1, hash3);
    }
    
    #[test]
    fn test_language_detection() {
        assert_eq!(Language::from_extension("rs"), Language::Rust);
        assert_eq!(Language::from_extension("py"), Language::Python);
        assert_eq!(Language::from_extension("ts"), Language::TypeScript);
        assert_eq!(Language::from_extension("js"), Language::JavaScript);
        assert_eq!(Language::from_extension("unknown"), Language::Unknown);
    }
}
