use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::time::Instant;

pub struct NashEquilibriumAlgorithm;

#[derive(Debug, Deserialize)]
struct PayoffMatrixData {
    row_payoffs: Vec<Vec<f64>>,
    col_payoffs: Vec<Vec<f64>>,
}

#[derive(Debug, Deserialize)]
struct NashInputData {
    matrix: PayoffMatrixData,
    max_iterations: Option<usize>,
    tolerance: Option<f64>,
}

#[derive(Debug, Serialize)]
struct NashResultData {
    row_strategy: Vec<f64>,
    col_strategy: Vec<f64>,
    row_expected_payoff: f64,
    col_expected_payoff: f64,
    iterations_used: usize,
    converged: bool,
}

impl Algorithm for NashEquilibriumAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "nash_equilibrium".to_string(),
            description: "Computes mixed strategy Nash Equilibrium using Fictitious Play.".to_string(),
            category: "game_theory".to_string(),
            tags: vec!["game_theory".to_string(), "nash".to_string(), "fictitious_play".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(K * R * C)".to_string(),
            complexity_space: "O(R + C)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: NashInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse NashEquilibrium input: {}", e))?;

        let n_rows = parsed.matrix.row_payoffs.len();
        let n_cols = if n_rows > 0 { parsed.matrix.row_payoffs[0].len() } else { 0 };
        if n_rows == 0 || n_cols == 0 {
            return Err(anyhow!("Payoff matrices must be non-empty."));
        }

        let max_iter = parsed.max_iterations.unwrap_or(500);
        let tol = parsed.tolerance.unwrap_or(1e-5);

        let mut row_counts = vec![1.0; n_rows];
        let mut col_counts = vec![1.0; n_cols];

        let mut prev_row_strat = vec![0.0; n_rows];
        let mut prev_col_strat = vec![0.0; n_cols];

        let mut iterations_used = 0;
        let mut converged = false;

        for iter in 0..max_iter {
            iterations_used = iter + 1;
            prev_row_strat.copy_from_slice(&row_counts);
            prev_col_strat.copy_from_slice(&col_counts);

            let total_r: f64 = row_counts.iter().sum();
            let total_c: f64 = col_counts.iter().sum();

            let row_strat: Vec<f64> = row_counts.iter().map(|c| c / total_r).collect();
            let col_strat: Vec<f64> = col_counts.iter().map(|c| c / total_c).collect();

            // Best response for row player
            let mut best_row = 0;
            let mut best_row_val = f64::NEG_INFINITY;
            for i in 0..n_rows {
                let mut val = 0.0;
                for j in 0..n_cols {
                    val += parsed.matrix.row_payoffs[i][j] * col_strat[j];
                }
                if val > best_row_val {
                    best_row_val = val;
                    best_row = i;
                }
            }

            // Best response for col player
            let mut best_col = 0;
            let mut best_col_val = f64::NEG_INFINITY;
            for j in 0..n_cols {
                let mut val = 0.0;
                for i in 0..n_rows {
                    val += parsed.matrix.col_payoffs[i][j] * row_strat[i];
                }
                if val > best_col_val {
                    best_col_val = val;
                    best_col = j;
                }
            }

            row_counts[best_row] += 1.0;
            col_counts[best_col] += 1.0;

            // Check convergence
            let mut max_diff = 0.0;
            for i in 0..n_rows {
                let diff = (row_counts[i] / (iter as f64 + n_rows as f64)
                    - prev_row_strat[i] / (iter.max(1) as f64 + n_rows as f64 - 1.0)).abs();
                if diff > max_diff { max_diff = diff; }
            }
            for j in 0..n_cols {
                let diff = (col_counts[j] / (iter as f64 + n_cols as f64)
                    - prev_col_strat[j] / (iter.max(1) as f64 + n_cols as f64 - 1.0)).abs();
                if diff > max_diff { max_diff = diff; }
            }

            if max_diff < tol && iter > 20 {
                converged = true;
                break;
            }
        }

        let total_r: f64 = row_counts.iter().sum();
        let total_c: f64 = col_counts.iter().sum();
        let final_row_strat: Vec<f64> = row_counts.iter().map(|c| c / total_r).collect();
        let final_col_strat: Vec<f64> = col_counts.iter().map(|c| c / total_c).collect();

        let mut row_expected_payoff = 0.0;
        let mut col_expected_payoff = 0.0;
        for i in 0..n_rows {
            for j in 0..n_cols {
                let weight = final_row_strat[i] * final_col_strat[j];
                row_expected_payoff += weight * parsed.matrix.row_payoffs[i][j];
                col_expected_payoff += weight * parsed.matrix.col_payoffs[i][j];
            }
        }

        let elapsed = start_time.elapsed().as_millis();

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(NashResultData {
                row_strategy: final_row_strat,
                col_strategy: final_col_strat,
                row_expected_payoff,
                col_expected_payoff,
                iterations_used,
                converged,
            })?,
            execution_time_ms: elapsed,
            message: Some(format!("Nash equilibrium calculated in {} iterations.", iterations_used)),
        })
    }
}
