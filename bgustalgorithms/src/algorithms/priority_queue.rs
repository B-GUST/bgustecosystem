use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriorityNode {
    pub id: String,
    pub priority: i64,
    pub payload: serde_json::Value,
}

impl PartialEq for PriorityNode {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority && self.id == other.id
    }
}

impl Eq for PriorityNode {}

impl PartialOrd for PriorityNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PriorityNode {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority.cmp(&other.priority).then_with(|| self.id.cmp(&other.id))
    }
}

pub struct PriorityQueueAlgorithm;

#[derive(Debug, Deserialize)]
struct PriorityQueueInputData {
    nodes: Vec<PriorityNode>,
    min_first: Option<bool>,
}

#[derive(Debug, Serialize)]
struct PriorityQueueResultData {
    sorted_nodes: Vec<PriorityNode>,
}

impl Algorithm for PriorityQueueAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "priority_queue".to_string(),
            description: "Priority Queue sorting and scheduling using BinaryHeap and Reverse wrappers.".to_string(),
            category: "data_structure".to_string(),
            tags: vec!["priority".to_string(), "heap".to_string(), "scheduling".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(N log N)".to_string(),
            complexity_space: "O(N)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: PriorityQueueInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse PriorityQueue input: {}", e))?;

        let min_first = parsed.min_first.unwrap_or(false);
        let mut sorted_nodes = Vec::with_capacity(parsed.nodes.len());

        if min_first {
            let mut heap = BinaryHeap::new();
            for node in parsed.nodes {
                heap.push(Reverse(node));
            }
            while let Some(Reverse(node)) = heap.pop() {
                sorted_nodes.push(node);
            }
        } else {
            let mut heap = BinaryHeap::new();
            for node in parsed.nodes {
                heap.push(node);
            }
            while let Some(node) = heap.pop() {
                sorted_nodes.push(node);
            }
        }

        let elapsed = start_time.elapsed().as_millis();

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(PriorityQueueResultData { sorted_nodes })?,
            execution_time_ms: elapsed,
            message: Some("Priority queue ordering completed.".to_string()),
        })
    }
}
