//! Bedrock CLI tool

use anyhow::Result;
use bedrock_core::{index_codebase, execute_query};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "bedrock")]
#[command(about = "Deterministic code intelligence platform")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Index a codebase
    Index {
        /// Path to the codebase directory
        path: PathBuf,
        /// Output file for the graph
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Query a codebase
    Query {
        /// Path to the graph file
        graph: PathBuf,
        /// Query string
        query: String,
        /// Output format (json, table)
        #[arg(short, long, default_value = "table")]
        format: String,
    },
    /// Show statistics about a codebase
    Stats {
        /// Path to the graph file
        graph: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Index { path, output } => {
            println!("Indexing codebase at: {}", path.display());
            
            let graph = index_codebase(&path)?;
            let stats = graph.stats();
            
            println!("Indexing complete!");
            println!("Files: {}", stats.file_count);
            println!("Symbols: {}", stats.symbol_count);
            println!("Edges: {}", stats.edge_count);
            
            if let Some(output_path) = output {
                let serializable = graph.to_serializable();
                let json = serde_json::to_string_pretty(&serializable)?;
                std::fs::write(&output_path, json)?;
                println!("Graph saved to: {}", output_path.display());
            }
        }
        Commands::Query { graph, query, format } => {
            let graph_content = std::fs::read_to_string(&graph)?;
            let serializable: bedrock_core::graph::SerializableCodeGraph = serde_json::from_str(&graph_content)?;
            let graph = bedrock_core::graph::CodeGraph::from_serializable(serializable);
            
            println!("Executing query: {}", query);
            
            let results = execute_query(&graph, &query)?;
            
            match format.as_str() {
                "json" => {
                    let json = serde_json::to_string_pretty(&results)?;
                    println!("{}", json);
                }
                "table" => {
                    println!("Results ({} found):", results.len());
                    for (i, result) in results.iter().enumerate() {
                        match &result.data {
                            bedrock_core::query::ResultData::Symbol(symbol) => {
                                println!("{}. {} ({}) - {}:{}",
                                    i + 1,
                                    symbol.name,
                                    format!("{:?}", symbol.kind).to_lowercase(),
                                    symbol.file_path,
                                    symbol.line
                                );
                            }
                            bedrock_core::query::ResultData::Count(count) => {
                                println!("Count: {}", count);
                            }
                            _ => {
                                println!("{}. {:?}", i + 1, result.data);
                            }
                        }
                    }
                }
                _ => {
                    eprintln!("Unknown format: {}", format);
                }
            }
        }
        Commands::Stats { graph } => {
            let graph_content = std::fs::read_to_string(&graph)?;
            let serializable: bedrock_core::graph::SerializableCodeGraph = serde_json::from_str(&graph_content)?;
            let graph = bedrock_core::graph::CodeGraph::from_serializable(serializable);
            
            let stats = graph.stats();
            
            println!("Codebase Statistics:");
            println!("  Total entities: {}", stats.entity_count);
            println!("  Files: {}", stats.file_count);
            println!("  Symbols: {}", stats.symbol_count);
            println!("  Relationships: {}", stats.edge_count);
            
            // Language breakdown
            use std::collections::HashMap;
            let mut lang_counts: HashMap<bedrock_core::types::Language, usize> = HashMap::new();
            
            for (_, file) in graph.files() {
                *lang_counts.entry(file.language).or_insert(0) += 1;
            }
            
            println!("\nLanguages:");
            for (lang, count) in lang_counts {
                println!("  {}: {} files", lang.as_str(), count);
            }
        }
    }
    
    Ok(())
}
