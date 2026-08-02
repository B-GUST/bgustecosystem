use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::time::Instant;

pub struct LinearRegressionAlgorithm;

#[derive(Debug, Deserialize)]
struct LinearRegressionInputData {
    x: Vec<f64>,
    y: Vec<f64>,
    learning_rate: Option<f64>,
    epochs: Option<usize>,
}

#[derive(Debug, Serialize)]
struct LinearRegressionResultData {
    weight: f64,
    bias: f64,
    final_mse_loss: f64,
    r2_score: f64,
}

impl Algorithm for LinearRegressionAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "linear_regression".to_string(),
            description: "Gradient descent linear regression fitting y = w*x + b.".to_string(),
            category: "classical_ml".to_string(),
            tags: vec!["regression".to_string(), "gradient_descent".to_string(), "ml".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(epochs * N)".to_string(),
            complexity_space: "O(1)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: LinearRegressionInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse LinearRegression input: {}", e))?;

        if parsed.x.len() != parsed.y.len() || parsed.x.is_empty() {
            return Err(anyhow!("x and y vectors must be non-empty and equal length."));
        }

        let n = parsed.x.len() as f64;
        let lr = parsed.learning_rate.unwrap_or(0.01);
        let epochs = parsed.epochs.unwrap_or(200);

        let mut w = 0.0f64;
        let mut b = 0.0f64;
        let mut final_loss = 0.0f64;

        for _ in 0..epochs {
            let mut dw = 0.0;
            let mut db = 0.0;
            let mut loss = 0.0;

            for i in 0..parsed.x.len() {
                let xi = parsed.x[i];
                let yi = parsed.y[i];
                let pred = w * xi + b;
                let err = pred - yi;
                dw += err * xi;
                db += err;
                loss += err * err;
            }

            w -= lr * (dw / n);
            b -= lr * (db / n);
            final_loss = loss / (2.0 * n);
        }

        // Calculate R^2 score
        let y_mean = parsed.y.iter().sum::<f64>() / n;
        let ss_tot: f64 = parsed.y.iter().map(|yi| (yi - y_mean).powi(2)).sum();
        let ss_res: f64 = parsed.x.iter().zip(parsed.y.iter()).map(|(&xi, &yi)| (yi - (w * xi + b)).powi(2)).sum();
        let r2_score = if ss_tot == 0.0 { 1.0 } else { 1.0 - (ss_res / ss_tot) };

        let elapsed = start_time.elapsed().as_millis();

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(LinearRegressionResultData {
                weight: w,
                bias: b,
                final_mse_loss: final_loss,
                r2_score,
            })?,
            execution_time_ms: elapsed,
            message: Some(format!("Linear regression fit completed. w={:.4}, b={:.4}", w, b)),
        })
    }
}
