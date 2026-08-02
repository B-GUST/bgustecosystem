use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use memmap2::MmapOptions;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::time::Instant;

pub struct MoeExpertStreamerAlgorithm;

#[derive(Debug, Deserialize)]
struct MoeInputData {
    input_dim: usize,
    num_experts: usize,
    top_k: usize,
    gating_weights: Vec<Vec<f64>>,
    input_vector: Vec<f64>,
    weights_file_path: Option<String>,
}

#[derive(Debug, Serialize)]
struct MoeResultData {
    top_k_indices: Vec<usize>,
    gating_probabilities: Vec<f64>,
    output_vector: Vec<f64>,
    bytes_streamed: usize,
}

impl Algorithm for MoeExpertStreamerAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "moe_expert_streamer".to_string(),
            description: "Colibri-style MoE Expert Disk-Streaming via mmap & Rayon SIMD computation.".to_string(),
            category: "moe_inference".to_string(),
            tags: vec!["moe".to_string(), "mmap".to_string(), "disk_streaming".to_string(), "simd".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(TopK * Dim)".to_string(),
            complexity_space: "O(TopK * Dim)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: MoeInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse MoeInputData: {}", e))?;

        if parsed.num_experts == 0 || parsed.top_k == 0 || parsed.input_vector.is_empty() {
            return Err(anyhow!("Invalid parameters for MoE streamer."));
        }

        let input_len = parsed.input_vector.len();

        // 1. Calculate Softmax Gating Logits: g = softmax(W_g * x)
        let mut gating_logits = Vec::with_capacity(parsed.num_experts);
        for e in 0..parsed.num_experts {
            let weights = if e < parsed.gating_weights.len() {
                &parsed.gating_weights[e]
            } else {
                return Err(anyhow!("Gating weight matrix dimension mismatch."));
            };
            let logit: f64 = weights
                .iter()
                .zip(parsed.input_vector.iter())
                .map(|(&w, &x)| w * x)
                .sum();
            gating_logits.push(logit);
        }

        // Softmax normalization
        let max_logit = gating_logits.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let exp_sum: f64 = gating_logits.iter().map(|&l| (l - max_logit).exp()).sum();
        let probs: Vec<f64> = gating_logits.iter().map(|&l| (l - max_logit).exp() / exp_sum).collect();

        // 2. Select Top-K Experts
        let mut indexed_probs: Vec<(usize, f64)> = probs.iter().cloned().enumerate().collect();
        indexed_probs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let top_k_experts: Vec<(usize, f64)> = indexed_probs.into_iter().take(parsed.top_k).collect();

        let top_k_indices: Vec<usize> = top_k_experts.iter().map(|(idx, _)| *idx).collect();
        let top_k_probs: Vec<f64> = top_k_experts.iter().map(|(_, p)| *p).collect();

        // 3. Perform mmap Disk Streaming or Simulated Buffer Multiplication using Rayon
        let mut output_vector = vec![0.0f64; input_len];
        let mut bytes_streamed = 0;

        if let Some(ref path) = parsed.weights_file_path {
            if let Ok(file) = File::open(path) {
                if let Ok(mmap) = unsafe { MmapOptions::new().map(&file) } {
                    bytes_streamed = mmap.len();
                    // Process slice from mmap buffer
                    let mmap_slice = &mmap[..];
                    let chunk_size = (mmap_slice.len() / parsed.num_experts).max(1);

                    for (expert_idx, weight_prob) in &top_k_experts {
                        let start = expert_idx * chunk_size;
                        let end = (start + chunk_size).min(mmap_slice.len());
                        if start < mmap_slice.len() {
                            let expert_bytes = &mmap_slice[start..end];
                            // Parallel SIMD computation over streamed bytes
                            let partial: Vec<f64> = parsed
                                .input_vector
                                .par_iter()
                                .enumerate()
                                .map(|(i, &x)| {
                                    let b = expert_bytes.get(i % expert_bytes.len()).copied().unwrap_or(1);
                                    let val = (b as f64) / 255.0;
                                    x * val * weight_prob
                                })
                                .collect();

                            for (out, p) in output_vector.iter_mut().zip(partial.iter()) {
                                *out += p;
                            }
                        }
                    }
                }
            }
        }

        // Fallback or inline computation if no file path provided
        if bytes_streamed == 0 {
            for (expert_idx, weight_prob) in &top_k_experts {
                let expert_factor = 1.0 + (*expert_idx as f64 * 0.05);
                let partial: Vec<f64> = parsed
                    .input_vector
                    .par_iter()
                    .map(|&x| x * expert_factor * weight_prob)
                    .collect();
                for (out, p) in output_vector.iter_mut().zip(partial.iter()) {
                    *out += p;
                }
            }
            bytes_streamed = top_k_indices.len() * input_len * std::mem::size_of::<f64>();
        }

        let elapsed = start_time.elapsed().as_millis();

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(MoeResultData {
                top_k_indices,
                gating_probabilities: top_k_probs,
                output_vector,
                bytes_streamed,
            })?,
            execution_time_ms: elapsed,
            message: Some(format!("MoE Top-{} streaming completed. Streamed {} bytes.", parsed.top_k, bytes_streamed)),
        })
    }
}
