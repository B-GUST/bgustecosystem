use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

pub struct DfsAlgorithm;

#[derive(Debug, Deserialize)]
struct DfsInputData {
    start: String,
    target: Option<String>,
    edges: HashMap<String, Vec<String>>,
}

#[derive(Debug, Serialize)]
struct DfsResultData {
    visited_order: Vec<String>,
    path_found: bool,
}

impl Algorithm for DfsAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "dfs".to_string(),
            description: "Depth-First Search graph traversal.".to_string(),
            category: "graph_traversal".to_string(),
            tags: vec!["graph".to_string(), "dfs".to_string(), "search".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(V + E)".to_string(),
            complexity_space: "O(V)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed_data: DfsInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse DFS input data: {}", e))?;

        let mut visited_order = Vec::new();
        let mut visited = HashSet::new();
        let mut stack = Vec::new();

        stack.push(parsed_data.start.clone());
        let mut path_found = false;

        while let Some(current) = stack.pop() {
            if visited.contains(&current) {
                continue;
            }
            visited.insert(current.clone());
            visited_order.push(current.clone());

            if let Some(ref target) = parsed_data.target {
                if &current == target {
                    path_found = true;
                    break;
                }
            }

            if let Some(neighbors) = parsed_data.edges.get(&current) {
                for neighbor in neighbors.iter().rev() {
                    if !visited.contains(neighbor) {
                        stack.push(neighbor.clone());
                    }
                }
            }
        }

        let elapsed = start_time.elapsed().as_millis();
        let result_data = DfsResultData {
            visited_order,
            path_found,
        };

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(result_data)?,
            execution_time_ms: elapsed,
            message: Some("DFS traversal completed successfully.".to_string()),
        })
    }
}
