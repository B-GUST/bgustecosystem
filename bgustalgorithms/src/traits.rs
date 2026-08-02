use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;

/// Metadata describing an algorithm in the catalog.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AlgorithmMetadata {
    pub name: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub version: String,
    pub complexity_time: String,
    pub complexity_space: String,
}

/// Generic input payload for algorithm execution.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AlgorithmInput {
    pub params: HashMap<String, serde_json::Value>,
    pub data: serde_json::Value,
}

/// Generic output payload from algorithm execution.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AlgorithmOutput {
    pub success: bool,
    pub result: serde_json::Value,
    pub execution_time_ms: u128,
    pub message: Option<String>,
}

/// Core trait implemented by all algorithms in the forged catalog.
pub trait Algorithm: Send + Sync {
    fn metadata(&self) -> AlgorithmMetadata;
    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput>;
}
