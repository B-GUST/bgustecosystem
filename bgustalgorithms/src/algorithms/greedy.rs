use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

pub struct GreedySearchAlgorithm;

#[derive(Debug, Deserialize)]
struct WeightedEdge {
    target: String,
    cost: f64,
}

#[derive(Debug, Deserialize)]
struct GreedyInputData {
    start: String,
    target: String,
    heuristics: HashMap<String, f64>,
    edges: HashMap<String, Vec<WeightedEdge>>,
}

#[derive(Debug, Serialize)]
struct GreedyResultData {
    path: Vec<String>,
    total_cost: f64,
}

impl Algorithm for GreedySearchAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "greedy_search".to_string(),
            description: "Greedy Best-First Search guided by heuristic cost estimation.".to_string(),
            category: "heuristic_search".to_string(),
            tags: vec!["graph".to_string(), "greedy".to_string(), "heuristic".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(B^M)".to_string(),
            complexity_space: "O(B^M)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: GreedyInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse Greedy input: {}", e))?;

        let mut path = vec![parsed.start.clone()];
        let mut curr = parsed.start.clone();
        let mut total_cost = 0.0;
        let mut visited = std::collections::HashSet::new();
        visited.insert(curr.clone());

        while curr != parsed.target {
            if let Some(neighbors) = parsed.edges.get(&curr) {
                let best_next = neighbors
                    .iter()
                    .filter(|edge| !visited.contains(&edge.target))
                    .min_by(|a, b| {
                        let h_a = parsed.heuristics.get(&a.target).cloned().unwrap_or(f64::INFINITY);
                        let h_b = parsed.heuristics.get(&b.target).cloned().unwrap_or(f64::INFINITY);
                        h_a.partial_cmp(&h_b).unwrap_or(std::cmp::Ordering::Equal)
                    });

                if let Some(edge) = best_next {
                    total_cost += edge.cost;
                    curr = edge.target.clone();
                    visited.insert(curr.clone());
                    path.push(curr.clone());
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        let elapsed = start_time.elapsed().as_millis();
        let success = curr == parsed.target;

        Ok(AlgorithmOutput {
            success,
            result: serde_json::to_value(GreedyResultData { path, total_cost })?,
            execution_time_ms: elapsed,
            message: Some(if success {
                "Target reached via greedy heuristic.".to_string()
            } else {
                "Greedy search trapped in local minima or dead end.".to_string()
            }),
        })
    }
}
