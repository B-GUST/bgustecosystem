use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::time::Instant;

pub struct LogisticRegressionAlgorithm;

#[derive(Debug, Deserialize)]
struct LogisticRegressionInputData {
    x: Vec<f64>,
    y: Vec<f64>, // 0.0 or 1.0 binary labels
    learning_rate: Option<f64>,
    epochs: Option<usize>,
}

#[derive(Debug, Serialize)]
struct LogisticRegressionResultData {
    weight: f64,
    bias: f64,
    final_log_loss: f64,
    accuracy: f64,
}

impl Algorithm for LogisticRegressionAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "logistic_regression".to_string(),
            description: "Binary classification logistic regression fitting z = w*x + b with sigmoid.".to_string(),
            category: "classical_ml".to_string(),
            tags: vec!["classification".to_string(), "logistic".to_string(), "ml".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(epochs * N)".to_string(),
            complexity_space: "O(1)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: LogisticRegressionInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse LogisticRegression input: {}", e))?;

        if parsed.x.len() != parsed.y.len() || parsed.x.is_empty() {
            return Err(anyhow!("x and y vectors must be non-empty and equal length."));
        }

        let n = parsed.x.len() as f64;
        let lr = parsed.learning_rate.unwrap_or(0.1);
        let epochs = parsed.epochs.unwrap_or(200);

        let sigmoid = |z: f64| -> f64 { 1.0 / (1.0 + (-z).exp()) };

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
                let pred = sigmoid(w * xi + b);
                let err = pred - yi;
                dw += err * xi;
                db += err;

                let clip_pred = pred.max(1e-15).min(1.0 - 1e-15);
                loss += -yi * clip_pred.ln() - (1.0 - yi) * (1.0 - clip_pred).ln();
            }

            w -= lr * (dw / n);
            b -= lr * (db / n);
            final_loss = loss / n;
        }

        // Calculate binary accuracy
        let mut correct = 0;
        for i in 0..parsed.x.len() {
            let pred_class = if sigmoid(w * parsed.x[i] + b) >= 0.5 { 1.0 } else { 0.0 };
            if (pred_class - parsed.y[i]).abs() < 1e-5 {
                correct += 1;
            }
        }
        let accuracy = (correct as f64) / n;

        let elapsed = start_time.elapsed().as_millis();

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(LogisticRegressionResultData {
                weight: w,
                bias: b,
                final_log_loss: final_loss,
                accuracy,
            })?,
            execution_time_ms: elapsed,
            message: Some(format!("Logistic regression completed. Accuracy: {:.2}%", accuracy * 100.0)),
        })
    }
}
