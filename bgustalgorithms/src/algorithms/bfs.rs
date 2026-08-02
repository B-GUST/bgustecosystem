use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

pub struct BfsAlgorithm;

#[derive(Debug, Deserialize)]
struct BfsInputData {
    start: String,
    target: Option<String>,
    edges: HashMap<String, Vec<String>>,
}

#[derive(Debug, Serialize)]
struct BfsResultData {
    visited_order: Vec<String>,
    shortest_path: Option<Vec<String>>,
}

impl Algorithm for BfsAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "bfs".to_string(),
            description: "Breadth-First Search graph traversal and shortest path search.".to_string(),
            category: "graph_traversal".to_string(),
            tags: vec!["graph".to_string(), "bfs".to_string(), "search".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(V + E)".to_string(),
            complexity_space: "O(V)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed_data: BfsInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse BFS input data: {}", e))?;

        let mut visited_order = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let mut queue = VecDeque::new();
        let mut parent = HashMap::new();

        queue.push_back(parsed_data.start.clone());
        visited.insert(parsed_data.start.clone());

        let mut found = false;

        while let Some(current) = queue.pop_front() {
            visited_order.push(current.clone());

            if let Some(ref target) = parsed_data.target {
                if &current == target {
                    found = true;
                    break;
                }
            }

            if let Some(neighbors) = parsed_data.edges.get(&current) {
                for neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        visited.insert(neighbor.clone());
                        parent.insert(neighbor.clone(), current.clone());
                        queue.push_back(neighbor.clone());
                    }
                }
            }
        }

        let shortest_path = if let Some(ref target) = parsed_data.target {
            if found || visited.contains(target) {
                let mut path = Vec::new();
                let mut curr = target.clone();
                path.push(curr.clone());
                while let Some(p) = parent.get(&curr) {
                    path.push(p.clone());
                    curr = p.clone();
                }
                path.reverse();
                Some(path)
            } else {
                None
            }
        } else {
            None
        };

        let elapsed = start_time.elapsed().as_millis();
        let result_data = BfsResultData {
            visited_order,
            shortest_path,
        };

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(result_data)?,
            execution_time_ms: elapsed,
            message: Some("BFS traversal completed successfully.".to_string()),
        })
    }
}
