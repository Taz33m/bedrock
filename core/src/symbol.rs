//! Symbol resolution and cross-file linking

use crate::graph::{CodeGraph, Entity};
use crate::types::*;
use anyhow::Result;
use std::collections::HashMap;

/// Symbol resolver for cross-file symbol resolution
pub struct SymbolResolver {
    /// Cache of symbol definitions by name
    symbol_cache: HashMap<String, Vec<EntityId>>,
    /// Cache of import relationships
    import_cache: HashMap<EntityId, Vec<EntityId>>,
}

impl SymbolResolver {
    /// Create a new symbol resolver
    pub fn new() -> Self {
        Self {
            symbol_cache: HashMap::new(),
            import_cache: HashMap::new(),
        }
    }
    
    /// Build symbol resolution maps from the graph
    pub fn build_maps(&mut self, graph: &CodeGraph) -> Result<()> {
        // Build symbol cache
        for (symbol_id, symbol) in graph.symbols() {
            let entry = self.symbol_cache
                .entry(symbol.name.clone())
                .or_insert_with(Vec::new);
            entry.push(*symbol_id);
        }
        
        // Build import cache
        for (file_id, _) in graph.files() {
            let imported_modules = self.find_imported_modules(graph, *file_id);
            self.import_cache.insert(*file_id, imported_modules);
        }
        
        Ok(())
    }
    
    /// Find imported modules for a file
    fn find_imported_modules(&self, graph: &CodeGraph, file_id: EntityId) -> Vec<EntityId> {
        graph.outgoing_edges(file_id)
            .into_iter()
            .filter(|(_, edge_kind)| *edge_kind == EdgeKind::Imports)
            .map(|(target_id, _)| target_id)
            .collect()
    }
    
    /// Resolve a symbol name in the context of a file
    pub fn resolve_symbol(&self, graph: &CodeGraph, name: &str, file_id: EntityId) -> Vec<EntityId> {
        // First, look for symbols in the same file
        let same_file_symbols: Vec<EntityId> = graph.symbols()
            .filter(|(_, symbol)| symbol.file_id == file_id && symbol.name == name)
            .map(|(id, _)| *id)
            .collect();
        
        if !same_file_symbols.is_empty() {
            return same_file_symbols;
        }
        
        // Then, look in imported modules
        if let Some(imported_modules) = self.import_cache.get(&file_id) {
            for module_id in imported_modules {
                let module_symbols: Vec<EntityId> = graph.symbols()
                    .filter(|(_, symbol)| symbol.file_id == *module_id && symbol.name == name)
                    .map(|(id, _)| *id)
                    .collect();
                
                if !module_symbols.is_empty() {
                    return module_symbols;
                }
            }
        }
        
        // Finally, look globally (with some heuristics)
        if let Some(global_matches) = self.symbol_cache.get(name) {
            // Prefer public symbols
            let public_symbols: Vec<EntityId> = global_matches.iter()
                .filter(|&&id| {
                    if let Some(Entity::Symbol(symbol)) = graph.get_entity(id) {
                        symbol.visibility == Visibility::Public
                    } else {
                        false
                    }
                })
                .copied()
                .collect();
            
            if !public_symbols.is_empty() {
                return public_symbols;
            }
            
            // Return all matches if no public ones found
            return global_matches.clone();
        }
        
        Vec::new()
    }
    
    /// Find all references to a symbol
    pub fn find_references(&self, graph: &CodeGraph, symbol_id: EntityId) -> Vec<EntityId> {
        graph.incoming_edges(symbol_id)
            .into_iter()
            .filter(|(_, edge_kind)| *edge_kind == EdgeKind::References)
            .map(|(source_id, _)| source_id)
            .collect()
    }
    
    /// Find all symbols called by a function
    pub fn find_called_symbols(&self, graph: &CodeGraph, function_id: EntityId) -> Vec<EntityId> {
        graph.outgoing_edges(function_id)
            .into_iter()
            .filter(|(_, edge_kind)| *edge_kind == EdgeKind::Calls)
            .map(|(target_id, _)| target_id)
            .collect()
    }
    
    /// Check if a symbol is part of the public API
    pub fn is_public_api(&self, graph: &CodeGraph, symbol_id: EntityId) -> bool {
        if let Some(Entity::Symbol(symbol)) = graph.get_entity(symbol_id) {
            symbol.visibility == Visibility::Public
        } else {
            false
        }
    }
    
    /// Get the public API of a module/file
    pub fn get_public_api(&self, graph: &CodeGraph, file_id: EntityId) -> Vec<EntityId> {
        graph.symbols()
            .filter(|(_, symbol)| symbol.file_id == file_id && symbol.visibility == Visibility::Public)
            .map(|(id, _)| *id)
            .collect()
    }
    
    /// Analyze symbol dependencies
    pub fn analyze_dependencies(&self, graph: &CodeGraph, symbol_id: EntityId) -> DependencyAnalysis {
        let mut analysis = DependencyAnalysis::new();
        
        // Find what this symbol depends on
        for (target_id, edge_kind) in graph.outgoing_edges(symbol_id) {
            match edge_kind {
                EdgeKind::Calls => analysis.calls.push(target_id),
                EdgeKind::References => analysis.references.push(target_id),
                EdgeKind::Inherits => analysis.inherits.push(target_id),
                EdgeKind::Implements => analysis.implements.push(target_id),
                _ => {}
            }
        }
        
        // Find what depends on this symbol
        for (source_id, edge_kind) in graph.incoming_edges(symbol_id) {
            match edge_kind {
                EdgeKind::Calls => analysis.called_by.push(source_id),
                EdgeKind::References => analysis.referenced_by.push(source_id),
                EdgeKind::Inherits => analysis.inherited_by.push(source_id),
                EdgeKind::Implements => analysis.implemented_by.push(source_id),
                _ => {}
            }
        }
        
        analysis
    }
}

/// Analysis of symbol dependencies
#[derive(Debug, Clone, Default)]
pub struct DependencyAnalysis {
    pub calls: Vec<EntityId>,
    pub called_by: Vec<EntityId>,
    pub references: Vec<EntityId>,
    pub referenced_by: Vec<EntityId>,
    pub inherits: Vec<EntityId>,
    pub inherited_by: Vec<EntityId>,
    pub implements: Vec<EntityId>,
    pub implemented_by: Vec<EntityId>,
}

impl DependencyAnalysis {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn total_dependencies(&self) -> usize {
        self.calls.len() + self.references.len() + self.inherits.len() + self.implements.len()
    }
    
    pub fn total_dependents(&self) -> usize {
        self.called_by.len() + self.referenced_by.len() + self.inherited_by.len() + self.implemented_by.len()
    }
    
    pub fn is_leaf(&self) -> bool {
        self.total_dependents() == 0
    }
    
    pub fn is_root(&self) -> bool {
        self.total_dependencies() == 0
    }
}

impl Default for SymbolResolver {
    fn default() -> Self {
        Self::new()
    }
}
