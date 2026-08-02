use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::time::Instant;

pub struct MonteCarloRiskAlgorithm;

#[derive(Debug, Deserialize)]
struct MonteCarloRiskInputData {
    iterations: usize,
    base_success_rate: f64,
    token_cost_per_doc: f64,
    num_docs: usize,
}

#[derive(Debug, Serialize)]
struct MonteCarloRiskResultData {
    expected_success_rate: f64,
    successful_docs: usize,
    failed_docs: usize,
    estimated_total_cost: f64,
    confidence_95_cost_lower: f64,
    confidence_95_cost_upper: f64,
    risk_level: String,
}

impl Algorithm for MonteCarloRiskAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "monte_carlo_risk".to_string(),
            description: "Monte Carlo risk estimation & 95% confidence bounds calculation.".to_string(),
            category: "simulation".to_string(),
            tags: vec!["monte_carlo".to_string(), "risk".to_string(), "simulation".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(Iterations * NumDocs)".to_string(),
            complexity_space: "O(Iterations)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: MonteCarloRiskInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse MonteCarloRisk input: {}", e))?;

        if parsed.iterations == 0 || parsed.num_docs == 0 {
            return Err(anyhow!("iterations and num_docs must be > 0."));
        }

        use rand::Rng;
        let mut rng = rand::thread_rng();

        let mut total_successes = 0;
        let mut costs = Vec::with_capacity(parsed.iterations);

        for _ in 0..parsed.iterations {
            let mut sim_successes = 0;
            let mut sim_cost = 0.0;

            for _ in 0..parsed.num_docs {
                let rand_val: f64 = rng.gen();
                if rand_val <= parsed.base_success_rate {
                    sim_successes += 1;
                    sim_cost += parsed.token_cost_per_doc;
                } else {
                    sim_cost += parsed.token_cost_per_doc * 0.15;
                }
            }

            total_successes += sim_successes;
            costs.push(sim_cost);
        }

        let expected_success_rate = (total_successes as f64) / ((parsed.iterations * parsed.num_docs) as f64);
        let successful_docs = (parsed.num_docs as f64 * expected_success_rate).round() as usize;
        let failed_docs = parsed.num_docs - successful_docs;

        costs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let estimated_total_cost = costs.iter().sum::<f64>() / (parsed.iterations as f64);

        let lower_idx = (parsed.iterations as f64 * 0.025).round() as usize;
        let upper_idx = (parsed.iterations as f64 * 0.975).round() as usize;
        let confidence_95_cost_lower = costs[lower_idx.min(parsed.iterations - 1)];
        let confidence_95_cost_upper = costs[upper_idx.min(parsed.iterations - 1)];

        let failure_rate = 1.0 - expected_success_rate;
        let risk_level = if failure_rate > 0.3 {
            "High".to_string()
        } else if failure_rate > 0.1 {
            "Medium".to_string()
        } else {
            "Low".to_string()
        };

        let elapsed = start_time.elapsed().as_millis();

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(MonteCarloRiskResultData {
                expected_success_rate,
                successful_docs,
                failed_docs,
                estimated_total_cost,
                confidence_95_cost_lower,
                confidence_95_cost_upper,
                risk_level: risk_level.clone(),
            })?,
            execution_time_ms: elapsed,
            message: Some(format!("Monte Carlo simulation completed with {} risk level", risk_level)),
        })
    }
}
