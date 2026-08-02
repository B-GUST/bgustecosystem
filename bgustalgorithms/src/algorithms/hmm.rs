use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::time::Instant;

pub struct HmmAlgorithm;

#[derive(Debug, Deserialize)]
struct HmmInputData {
    states: Vec<String>,
    observations: Vec<String>,
    start_prob: Vec<f64>,
    trans_prob: Vec<Vec<f64>>,
    emit_prob: Vec<Vec<f64>>,
    observed_sequence: Vec<String>,
    mode: Option<String>, // "viterbi", "forward", "backward"
}

#[derive(Debug, Serialize)]
struct HmmResultData {
    mode: String,
    most_likely_states: Option<Vec<String>>,
    sequence_probability: Option<f64>,
}

impl Algorithm for HmmAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "hmm".to_string(),
            description: "Hidden Markov Model (HMM) algorithms: Viterbi decoding, Forward, Backward.".to_string(),
            category: "probabilistic_models".to_string(),
            tags: vec!["hmm".to_string(), "viterbi".to_string(), "probabilistic".to_string(), "sequence".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(T * N^2)".to_string(),
            complexity_space: "O(T * N)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: HmmInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse HMM input data: {}", e))?;

        let num_states = parsed.states.len();
        let num_obs = parsed.observed_sequence.len();
        if num_states == 0 || num_obs == 0 {
            return Err(anyhow!("Empty states or observations sequence."));
        }

        let mode = parsed.mode.as_deref().unwrap_or("viterbi");

        // Map observation string to index
        let obs_indices: Result<Vec<usize>> = parsed
            .observed_sequence
            .iter()
            .map(|s| {
                parsed
                    .observations
                    .iter()
                    .position(|obs| obs == s)
                    .ok_or_else(|| anyhow!("Observation '{}' not found in observation list.", s))
            })
            .collect();
        let obs_indices = obs_indices?;

        match mode {
            "viterbi" => {
                // Viterbi algorithm
                let mut viterbi = vec![vec![0.0; num_states]; num_obs];
                let mut backpointer = vec![vec![0; num_states]; num_obs];

                let first_obs = obs_indices[0];
                for s in 0..num_states {
                    viterbi[0][s] = parsed.start_prob[s] * parsed.emit_prob[s][first_obs];
                }

                for t in 1..num_obs {
                    let obs = obs_indices[t];
                    for s in 0..num_states {
                        let mut max_prob = 0.0;
                        let mut best_prev = 0;
                        for prev_s in 0..num_states {
                            let prob = viterbi[t - 1][prev_s] * parsed.trans_prob[prev_s][s];
                            if prob > max_prob {
                                max_prob = prob;
                                best_prev = prev_s;
                            }
                        }
                        viterbi[t][s] = max_prob * parsed.emit_prob[s][obs];
                        backpointer[t][s] = best_prev;
                    }
                }

                // Find best last state
                let mut best_last_state = 0;
                let mut max_final_prob = 0.0;
                for s in 0..num_states {
                    if viterbi[num_obs - 1][s] > max_final_prob {
                        max_final_prob = viterbi[num_obs - 1][s];
                        best_last_state = s;
                    }
                }

                // Traceback
                let mut state_path_idx = vec![0; num_obs];
                state_path_idx[num_obs - 1] = best_last_state;
                for t in (1..num_obs).rev() {
                    state_path_idx[t - 1] = backpointer[t][state_path_idx[t]];
                }

                let most_likely_states = state_path_idx
                    .into_iter()
                    .map(|idx| parsed.states[idx].clone())
                    .collect();

                let elapsed = start_time.elapsed().as_millis();
                Ok(AlgorithmOutput {
                    success: true,
                    result: serde_json::to_value(HmmResultData {
                        mode: "viterbi".to_string(),
                        most_likely_states: Some(most_likely_states),
                        sequence_probability: Some(max_final_prob),
                    })?,
                    execution_time_ms: elapsed,
                    message: Some("HMM Viterbi decoding completed successfully.".to_string()),
                })
            }
            "forward" => {
                // Forward algorithm
                let mut forward = vec![vec![0.0; num_states]; num_obs];
                let first_obs = obs_indices[0];

                for s in 0..num_states {
                    forward[0][s] = parsed.start_prob[s] * parsed.emit_prob[s][first_obs];
                }

                for t in 1..num_obs {
                    let obs = obs_indices[t];
                    for s in 0..num_states {
                        let mut sum_prev = 0.0;
                        for prev_s in 0..num_states {
                            sum_prev += forward[t - 1][prev_s] * parsed.trans_prob[prev_s][s];
                        }
                        forward[t][s] = sum_prev * parsed.emit_prob[s][obs];
                    }
                }

                let total_prob: f64 = forward[num_obs - 1].iter().sum();
                let elapsed = start_time.elapsed().as_millis();

                Ok(AlgorithmOutput {
                    success: true,
                    result: serde_json::to_value(HmmResultData {
                        mode: "forward".to_string(),
                        most_likely_states: None,
                        sequence_probability: Some(total_prob),
                    })?,
                    execution_time_ms: elapsed,
                    message: Some("HMM Forward algorithm completed successfully.".to_string()),
                })
            }
            _ => Err(anyhow!("Unsupported HMM mode: {}", mode)),
        }
    }
}
