pub mod bfs;
pub mod cosine_similarity;
pub mod dfs;
pub mod greedy;
pub mod hmm;
pub mod linear_regression;
pub mod logistic_regression;
pub mod moe_expert_streamer;
pub mod monte_carlo_risk;
pub mod nash_equilibrium;
pub mod pagerank;
pub mod priority_queue;
pub mod sentiment_lexicon;

use crate::traits::{Algorithm, AlgorithmMetadata};
use std::collections::HashMap;
use std::sync::Arc;

pub struct AlgorithmCatalog {
    algorithms: HashMap<String, Arc<dyn Algorithm>>,
}

impl AlgorithmCatalog {
    pub fn new() -> Self {
        let mut catalog = Self {
            algorithms: HashMap::new(),
        };

        catalog.register(Arc::new(bfs::BfsAlgorithm));
        catalog.register(Arc::new(dfs::DfsAlgorithm));
        catalog.register(Arc::new(greedy::GreedySearchAlgorithm));
        catalog.register(Arc::new(priority_queue::PriorityQueueAlgorithm));
        catalog.register(Arc::new(pagerank::PageRankAlgorithm));
        catalog.register(Arc::new(hmm::HmmAlgorithm));
        catalog.register(Arc::new(linear_regression::LinearRegressionAlgorithm));
        catalog.register(Arc::new(logistic_regression::LogisticRegressionAlgorithm));
        catalog.register(Arc::new(cosine_similarity::CosineSimilarityAlgorithm));
        catalog.register(Arc::new(sentiment_lexicon::SentimentLexiconAlgorithm));
        catalog.register(Arc::new(nash_equilibrium::NashEquilibriumAlgorithm));
        catalog.register(Arc::new(monte_carlo_risk::MonteCarloRiskAlgorithm));
        catalog.register(Arc::new(moe_expert_streamer::MoeExpertStreamerAlgorithm));

        catalog
    }

    pub fn register(&mut self, algo: Arc<dyn Algorithm>) {
        let meta = algo.metadata();
        self.algorithms.insert(meta.name.clone(), algo);
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn Algorithm>> {
        self.algorithms.get(name).cloned()
    }

    pub fn list(&self) -> Vec<AlgorithmMetadata> {
        self.algorithms.values().map(|a| a.metadata()).collect()
    }
}
