//! Python bindings for the bedrock core

use crate::graph::{CodeGraph, SerializableCodeGraph};
use crate::query::QueryEngine;
use crate::types::*;
use anyhow::Result;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::collections::HashMap;
use std::path::PathBuf;

/// Python wrapper for the code graph
#[pyclass(name = "CodeGraph")]
pub struct PyCodeGraph {
    inner: CodeGraph,
}

#[pymethods]
impl PyCodeGraph {
    /// Get statistics about the graph
    fn stats(&self) -> PyGraphStats {
        let stats = self.inner.stats();
        PyGraphStats {
            entity_count: stats.entity_count,
            file_count: stats.file_count,
            symbol_count: stats.symbol_count,
            edge_count: stats.edge_count,
        }
    }
    
    /// Find symbols by name
    fn find_symbols(&self, name: &str) -> Vec<PySymbol> {
        self.inner.find_symbols_by_name(name)
            .into_iter()
            .map(|symbol| PySymbol {
                name: symbol.name.clone(),
                kind: format!("{:?}", symbol.kind).to_lowercase(),
                visibility: format!("{:?}", symbol.visibility).to_lowercase(),
                file_path: "unknown".to_string(), // Would need file lookup
                line: symbol.span.start.line,
            })
            .collect()
    }
    
    /// Execute a query against the graph
    fn query(&self, query: &str) -> PyResult<Vec<PyQueryResult>> {
        let engine = QueryEngine::new(&self.inner);
        let results = engine.execute(query)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        
        let py_results: Vec<PyQueryResult> = results
            .into_iter()
            .map(|result| match result.data {
                crate::query::ResultData::Symbol(symbol) => PyQueryResult {
                    result_type: "symbol".to_string(),
                    symbol: Some(PySymbol {
                        name: symbol.name,
                        kind: format!("{:?}", symbol.kind).to_lowercase(),
                        visibility: format!("{:?}", symbol.visibility).to_lowercase(),
                        file_path: symbol.file_path,
                        line: symbol.line,
                    }),
                    count: None,
                    other: None,
                },
                crate::query::ResultData::Count(count) => PyQueryResult {
                    result_type: "count".to_string(),
                    symbol: None,
                    count: Some(count),
                    other: None,
                },
                _ => PyQueryResult {
                    result_type: "other".to_string(),
                    symbol: None,
                    count: None,
                    other: Some(format!("{:?}", result.data)),
                },
            })
            .collect();
        
        Ok(py_results)
    }
}

/// Python wrapper for graph statistics
#[pyclass(name = "GraphStats")]
#[derive(Clone)]
pub struct PyGraphStats {
    pub entity_count: usize,
    pub file_count: usize,
    pub symbol_count: usize,
    pub edge_count: usize,
}

#[pymethods]
impl PyGraphStats {
    #[getter]
    fn entity_count(&self) -> usize {
        self.entity_count
    }
    
    #[getter]
    fn file_count(&self) -> usize {
        self.file_count
    }
    
    #[getter]
    fn symbol_count(&self) -> usize {
        self.symbol_count
    }
    
    #[getter]
    fn edge_count(&self) -> usize {
        self.edge_count
    }
}

/// Python wrapper for symbols
#[pyclass(name = "Symbol")]
#[derive(Clone)]
pub struct PySymbol {
    pub name: String,
    pub kind: String,
    pub visibility: String,
    pub file_path: String,
    pub line: u32,
}

#[pymethods]
impl PySymbol {
    #[getter]
    fn name(&self) -> &str {
        &self.name
    }
    
    #[getter]
    fn kind(&self) -> &str {
        &self.kind
    }
    
    #[getter]
    fn visibility(&self) -> &str {
        &self.visibility
    }
    
    #[getter]
    fn file_path(&self) -> &str {
        &self.file_path
    }
    
    #[getter]
    fn line(&self) -> u32 {
        self.line
    }
}

/// Python wrapper for query results
#[pyclass(name = "QueryResult")]
#[derive(Clone)]
pub struct PyQueryResult {
    result_type: String,
    symbol: Option<PySymbol>,
    count: Option<usize>,
    other: Option<String>,
}

#[pymethods]
impl PyQueryResult {
    #[getter]
    fn result_type(&self) -> &str {
        &self.result_type
    }

    #[getter]
    fn symbol(&self) -> Option<PySymbol> {
        self.symbol.clone()
    }

    #[getter]
    fn count(&self) -> Option<usize> {
        self.count
    }

    #[getter]
    fn data(&self) -> Option<String> {
        self.other.clone()
    }

    fn is_symbol(&self) -> bool {
        self.result_type == "symbol"
    }

    fn is_count(&self) -> bool {
        self.result_type == "count"
    }
}

/// Main bedrock module functions
#[pyfunction]
fn index_codebase(path: &str) -> PyResult<PyCodeGraph> {
    let graph = crate::index_codebase(PathBuf::from(path))
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
    
    Ok(PyCodeGraph { inner: graph })
}

#[pyfunction]
fn load_graph(path: &str) -> PyResult<PyCodeGraph> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyIOError, _>(e.to_string()))?;

    let serializable: crate::graph::SerializableCodeGraph = serde_json::from_str(&content)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

    let graph = CodeGraph::from_serializable(serializable);
    Ok(PyCodeGraph { inner: graph })
}

#[pyfunction]
fn save_graph(graph: &PyCodeGraph, path: &str) -> PyResult<()> {
    let serializable = graph.inner.to_serializable();
    let content = serde_json::to_string_pretty(&serializable)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

    std::fs::write(path, content)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyIOError, _>(e.to_string()))?;

    Ok(())
}

/// Python module definition
#[pymodule]
#[pyo3(name = "_core")]
fn bedrock_core(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<PyCodeGraph>()?;
    m.add_class::<PyGraphStats>()?;
    m.add_class::<PySymbol>()?;
    m.add_class::<PyQueryResult>()?;
    
    m.add_function(wrap_pyfunction!(index_codebase, m)?)?;
    m.add_function(wrap_pyfunction!(load_graph, m)?)?;
    m.add_function(wrap_pyfunction!(save_graph, m)?)?;
    
    Ok(())
}
