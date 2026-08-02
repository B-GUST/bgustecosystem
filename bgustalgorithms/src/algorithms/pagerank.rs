use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

pub struct PageRankAlgorithm;

#[derive(Debug, Deserialize)]
struct PageRankInputData {
    nodes: Vec<String>,
    edges: HashMap<String, Vec<String>>,
    damping_factor: Option<f64>,
    max_iterations: Option<usize>,
    tolerance: Option<f64>,
}

#[derive(Debug, Serialize)]
struct PageRankResultData {
    scores: HashMap<String, f64>,
    iterations: usize,
    converged: bool,
}

impl Algorithm for PageRankAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "pagerank".to_string(),
            description: "PageRank graph ranking using Power Iteration method.".to_string(),
            category: "graph_analytics".to_string(),
            tags: vec!["pagerank".to_string(), "graph".to_string(), "ranking".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(K * (V + E))".to_string(),
            complexity_space: "O(V)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: PageRankInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse PageRank input: {}", e))?;

        let n = parsed.nodes.len();
        if n == 0 {
            return Err(anyhow!("Cannot run PageRank on empty node list."));
        }

        let damping = parsed.damping_factor.unwrap_or(0.85);
        let max_iter = parsed.max_iterations.unwrap_or(100);
        let tol = parsed.tolerance.unwrap_or(1e-6);

        let initial_score = 1.0 / (n as f64);
        let mut ranks: HashMap<String, f64> = parsed.nodes.iter().map(|node| (node.clone(), initial_score)).collect();

        let mut iterations = 0;
        let mut converged = false;

        for iter in 1..=max_iter {
            iterations = iter;
            let mut new_ranks: HashMap<String, f64> = HashMap::new();
            let base_score = (1.0 - damping) / (n as f64);

            for node in &parsed.nodes {
                new_ranks.insert(node.clone(), base_score);
            }

            let mut sink_rank_sum = 0.0;
            for node in &parsed.nodes {
                let out_degree = parsed.edges.get(node).map(|v| v.len()).unwrap_or(0);
                if out_degree == 0 {
                    sink_rank_sum += ranks.get(node).copied().unwrap_or(0.0);
                }
            }

            let sink_distribution = damping * sink_rank_sum / (n as f64);
            for node in &parsed.nodes {
                if let Some(r) = new_ranks.get_mut(node) {
                    *r += sink_distribution;
                }
            }

            for (src, neighbors) in &parsed.edges {
                if neighbors.is_empty() {
                    continue;
                }
                let src_rank = ranks.get(src).copied().unwrap_or(0.0);
                let share = damping * (src_rank / (neighbors.len() as f64));
                for target in neighbors {
                    if let Some(target_rank) = new_ranks.get_mut(target) {
                        *target_rank += share;
                    }
                }
            }

            let mut diff = 0.0;
            for node in &parsed.nodes {
                let old_r = ranks.get(node).copied().unwrap_or(0.0);
                let new_r = new_ranks.get(node).copied().unwrap_or(0.0);
                diff += (new_r - old_r).abs();
            }

            ranks = new_ranks;
            if diff < tol {
                converged = true;
                break;
            }
        }

        let elapsed = start_time.elapsed().as_millis();

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(PageRankResultData {
                scores: ranks,
                iterations,
                converged,
            })?,
            execution_time_ms: elapsed,
            message: Some(format!("PageRank finished in {} iterations (converged: {}).", iterations, converged)),
        })
    }
}
