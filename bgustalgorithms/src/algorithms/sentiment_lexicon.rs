use crate::traits::{Algorithm, AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::time::Instant;

pub struct SentimentLexiconAlgorithm;

#[derive(Debug, Deserialize)]
struct SentimentLexiconInputData {
    text: String,
    positive_words: Option<Vec<String>>,
    negative_words: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
struct SentimentLexiconResultData {
    sentiment: String,
    confidence_score: f64,
    positive_hits: usize,
    negative_hits: usize,
}

impl Algorithm for SentimentLexiconAlgorithm {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            name: "sentiment_lexicon".to_string(),
            description: "Rule and lexicon-based text polarity sentiment analyzer.".to_string(),
            category: "text_analytics".to_string(),
            tags: vec!["nlp".to_string(), "sentiment".to_string(), "lexicon".to_string()],
            version: "1.0.0".to_string(),
            complexity_time: "O(K * Length)".to_string(),
            complexity_space: "O(1)".to_string(),
        }
    }

    fn run(&self, input: AlgorithmInput) -> Result<AlgorithmOutput> {
        let start_time = Instant::now();
        let parsed: SentimentLexiconInputData = serde_json::from_value(input.data)
            .map_err(|e| anyhow!("Failed to parse SentimentLexicon input: {}", e))?;

        let default_pos = vec!["excelente", "bueno", "exito", "ganancia", "aprobar", "positivo", "success", "good", "great", "perfect"];
        let default_neg = vec!["malo", "error", "perdida", "rechazar", "falla", "negativo", "fail", "bad", "loss", "decline"];

        let pos_words: Vec<String> = parsed
            .positive_words
            .unwrap_or_else(|| default_pos.iter().map(|&s| s.to_string()).collect());
        let neg_words: Vec<String> = parsed
            .negative_words
            .unwrap_or_else(|| default_neg.iter().map(|&s| s.to_string()).collect());

        let text_lower = parsed.text.to_lowercase();
        let mut pos_count = 0;
        let mut neg_count = 0;

        for word in &pos_words {
            pos_count += text_lower.matches(&word.to_lowercase()).count();
        }
        for word in &neg_words {
            neg_count += text_lower.matches(&word.to_lowercase()).count();
        }

        let total_hits = pos_count + neg_count;
        let (sentiment, confidence_score) = if total_hits == 0 {
            ("Neutral".to_string(), 0.5f64)
        } else {
            let diff = pos_count as f64 - neg_count as f64;
            let ratio = diff / total_hits as f64;
            let confidence = (ratio + 1.0) / 2.0;
            if ratio > 0.1 {
                ("Positivo".to_string(), confidence)
            } else if ratio < -0.1 {
                ("Negativo".to_string(), confidence)
            } else {
                ("Neutral".to_string(), 0.5)
            }
        };

        let elapsed = start_time.elapsed().as_millis();

        Ok(AlgorithmOutput {
            success: true,
            result: serde_json::to_value(SentimentLexiconResultData {
                sentiment: sentiment.clone(),
                confidence_score,
                positive_hits: pos_count,
                negative_hits: neg_count,
            })?,
            execution_time_ms: elapsed,
            message: Some(format!("Sentiment classified as '{}' ({:.2} confidence)", sentiment, confidence_score)),
        })
    }
}
