//! Code graph data structure and operations

use crate::types::*;
use anyhow::Result;
use indexmap::IndexMap;
use petgraph::{graph::DiGraph, visit::EdgeRef};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Main code graph containing entities and relationships
#[derive(Debug, Clone)]
pub struct CodeGraph {
    /// All entities in the graph
    entities: IndexMap<EntityId, Entity>,
    /// Directed graph of relationships
    graph: DiGraph<EntityId, EdgeKind>,
    /// Mapping from entity IDs to graph node indices
    node_indices: HashMap<EntityId, petgraph::graph::NodeIndex>,
    /// Next available entity ID
    next_entity_id: u64,
}

/// Serializable representation of CodeGraph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerializableCodeGraph {
    pub entities: Vec<Entity>,
    pub edges: Vec<Edge>,
}

impl CodeGraph {
    /// Convert to serializable form
    pub fn to_serializable(&self) -> SerializableCodeGraph {
        let entities: Vec<Entity> = self.entities.values().cloned().collect();
        let edges: Vec<Edge> = self.graph.edge_indices()
            .filter_map(|edge_idx| {
                let (source_idx, target_idx) = self.graph.edge_endpoints(edge_idx)?;
                let source_id = self.graph[source_idx];
                let target_id = self.graph[target_idx];
                let kind = *self.graph.edge_weight(edge_idx)?;
                Some(Edge::new(kind, source_id, target_id))
            })
            .collect();
        SerializableCodeGraph { entities, edges }
    }

    /// Create from serializable form
    pub fn from_serializable(serializable: SerializableCodeGraph) -> Self {
        let mut graph = CodeGraph::new();

        // Find max entity ID to set next_entity_id
        let max_id = serializable.entities.iter()
            .map(|e| match e {
                Entity::File(f) => f.id.as_u64(),
                Entity::Symbol(s) => s.id.as_u64(),
            })
            .max()
            .unwrap_or(0);
        graph.next_entity_id = max_id + 1;

        // Add entities
        for entity in serializable.entities {
            graph.add_entity(entity);
        }

        // Add edges
        for edge in serializable.edges {
            let _ = graph.add_edge(edge);
        }

        graph
    }
}

/// Different types of entities in the code graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Entity {
    File(FileInfo),
    Symbol(Symbol),
}

impl CodeGraph {
    /// Create a new empty code graph
    pub fn new() -> Self {
        Self {
            entities: IndexMap::new(),
            graph: DiGraph::new(),
            node_indices: HashMap::new(),
            next_entity_id: 1,
        }
    }
    
    /// Generate a new unique entity ID
    pub fn next_entity_id(&mut self) -> EntityId {
        let id = EntityId::new(self.next_entity_id);
        self.next_entity_id += 1;
        id
    }
    
    /// Add an entity to the graph
    pub fn add_entity(&mut self, entity: Entity) -> EntityId {
        let id = match &entity {
            Entity::File(file) => file.id,
            Entity::Symbol(symbol) => symbol.id,
        };
        
        let node_index = self.graph.add_node(id);
        self.node_indices.insert(id, node_index);
        self.entities.insert(id, entity);
        
        id
    }
    
    /// Add an edge between two entities
    pub fn add_edge(&mut self, edge: Edge) -> Result<()> {
        let source_idx = self.node_indices.get(&edge.source)
            .ok_or_else(|| anyhow::anyhow!("Source entity not found: {:?}", edge.source))?
            .clone();
        let target_idx = self.node_indices.get(&edge.target)
            .ok_or_else(|| anyhow::anyhow!("Target entity not found: {:?}", edge.target))?
            .clone();
        
        self.graph.add_edge(source_idx, target_idx, edge.kind);
        Ok(())
    }
    
    /// Get an entity by ID
    pub fn get_entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }
    
    /// Get all entities
    pub fn entities(&self) -> impl Iterator<Item = (&EntityId, &Entity)> {
        self.entities.iter()
    }
    
    /// Get all files
    pub fn files(&self) -> impl Iterator<Item = (&EntityId, &FileInfo)> {
        self.entities.iter()
            .filter_map(|(id, entity)| {
                if let Entity::File(file) = entity {
                    Some((id, file))
                } else {
                    None
                }
            })
    }
    
    /// Get all symbols
    pub fn symbols(&self) -> impl Iterator<Item = (&EntityId, &Symbol)> {
        self.entities.iter()
            .filter_map(|(id, entity)| {
                if let Entity::Symbol(symbol) = entity {
                    Some((id, symbol))
                } else {
                    None
                }
            })
    }
    
    /// Find symbols by name
    pub fn find_symbols_by_name(&self, name: &str) -> Vec<&Symbol> {
        self.symbols()
            .filter(|(_, symbol)| symbol.name == name)
            .map(|(_, symbol)| symbol)
            .collect()
    }
    
    /// Get symbols in a file
    pub fn get_symbols_in_file(&self, file_id: EntityId) -> Vec<&Symbol> {
        self.symbols()
            .filter(|(_, symbol)| symbol.file_id == file_id)
            .map(|(_, symbol)| symbol)
            .collect()
    }
    
    /// Find outgoing edges from an entity
    pub fn outgoing_edges(&self, source_id: EntityId) -> Vec<(EntityId, EdgeKind)> {
        if let Some(source_idx) = self.node_indices.get(&source_id) {
            self.graph.edges(*source_idx)
                .map(|edge| {
                    let target_id = self.graph[edge.target()];
                    (target_id, *edge.weight())
                })
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Find incoming edges to an entity
    pub fn incoming_edges(&self, target_id: EntityId) -> Vec<(EntityId, EdgeKind)> {
        if let Some(target_idx) = self.node_indices.get(&target_id) {
            self.graph.edges_directed(*target_idx, petgraph::Direction::Incoming)
                .map(|edge| {
                    let source_id = self.graph[edge.source()];
                    (source_id, *edge.weight())
                })
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Get statistics about the graph
    pub fn stats(&self) -> GraphStats {
        let file_count = self.files().count();
        let symbol_count = self.symbols().count();
        let edge_count = self.graph.edge_count();
        
        GraphStats {
            entity_count: self.entities.len(),
            file_count,
            symbol_count,
            edge_count,
        }
    }
}

/// Graph statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphStats {
    pub entity_count: usize,
    pub file_count: usize,
    pub symbol_count: usize,
    pub edge_count: usize,
}

impl Default for CodeGraph {
    fn default() -> Self {
        Self::new()
    }
}
