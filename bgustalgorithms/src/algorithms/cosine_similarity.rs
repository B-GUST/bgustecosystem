use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

pub struct CosineSimilarityAlgorithm;

#[derive(Debug, Deserialize)]
struct CosineSimilarityInputData {
    vector_a: Vec<f64>,
    vector_b: Vec<f64>,
    tokens_a: Option<Vec<u32>>,
    tokens_b: Option<Vec<u32>>,
}

#[derive(Debug, Serialize)]
struct CosineSimilarityResultData {
    similarity: f64,
    dot_product: f64,
    norm_a: f64,
    norm_b: f64,
}

impl Algorithm for CosineSimilarityAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "cosine_similarity".to_string(),
            description: "Computes cosine similarity score between dense vectors or token frequency sets.".to_string(),
            category: "vector_analytics".to_string(),
            tags: vec!["cosine".to_string(), "similarity".to_string(), "vectors".to_string(), "embeddings".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(N)".to_string(),
            complexity_space: "O(1)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: CosineSimilarityInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse CosineSimilarity input: {}", e))?;

        let (dot_product, norm_a, norm_b) = if let (Some(ta), Some(tb)) = (parsed.tokens_a, parsed.tokens_b) {
            let mut freq_a = HashMap::new();
            for &t in &ta {
                *freq_a.entry(t).or_insert(0.0f64) += 1.0;
            }
            let mut freq_b = HashMap::new();
            for &t in &tb {
                *freq_b.entry(t).or_insert(0.0f64) += 1.0;
            }
            let mut all_tokens: HashSet<u32> = freq_a.keys().cloned().collect();
            all_tokens.extend(freq_b.keys());

            let mut dot = 0.0;
            let mut na = 0.0;
            let mut nb = 0.0;
            for token in all_tokens {
                let va = freq_a.get(&token).copied().unwrap_or(0.0);
                let vb = freq_b.get(&token).copied().unwrap_or(0.0);
                dot += va * vb;
                na += va * va;
                nb += vb * vb;
            }
            (dot, na.sqrt(), nb.sqrt())
        } else {
            if parsed.vector_a.len() != parsed.vector_b.len() || parsed.vector_a.is_empty() {
                return Err(anyhow!("vector_a and vector_b must be non-empty and equal length."));
            }
            let mut dot = 0.0;
            let mut na = 0.0;
            let mut nb = 0.0;
            for i in 0..parsed.vector_a.len() {
                let va = parsed.vector_a[i];
                let vb = parsed.vector_b[i];
                dot += va * vb;
                na += va * va;
                nb += vb * vb;
            }
            (dot, na.sqrt(), nb.sqrt())
        };

        let similarity = if norm_a == 0.0 || norm_b == 0.0 {
            0.0
        } else {
            dot_product / (norm_a * norm_b)
        };

        let elapsed = start_time.elapsed().as_millis();

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(CosineSimilarityResultData {
                similarity,
                dot_product,
                norm_a,
                norm_b,
            })?,
            execution_time_ms: elapsed,
            message: Some(format!("Cosine similarity score: {:.6}", similarity)),
        })
    }
}
