use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AlgorithmConfig {
    pub client_id: String,
    pub project_id: String,
    pub algorithm_name: String,
    pub parameters: serde_json::Value,
    pub enabled: bool,
    pub updated_at: String,
}

#[derive(Clone)]
pub struct ConfigStore {
    memory_store: Arc<RwLock<HashMap<String, AlgorithmConfig>>>,
}

impl ConfigStore {
    pub fn new() -> Self {
        Self {
            memory_store: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn make_key(client_id: &str, project_id: &str, algorithm_name: &str) -> String {
        format!("{}:{}:{}", client_id, project_id, algorithm_name)
    }

    pub async fn set(&self, config: AlgorithmConfig) -> Result<()> {
        let key = Self::make_key(&config.client_id, &config.project_id, &config.algorithm_name);
        let mut store = self.memory_store.write().await;
        store.insert(key, config);
        Ok(())
    }

    pub async fn get(&self, client_id: &str, project_id: &str, algorithm_name: &str) -> Result<Option<AlgorithmConfig>> {
        let key = Self::make_key(client_id, project_id, algorithm_name);
        let store = self.memory_store.read().await;
        Ok(store.get(&key).cloned())
    }

    pub async fn list(&self, client_id: &str, project_id: &str) -> Result<Vec<AlgorithmConfig>> {
        let store = self.memory_store.read().await;
        let prefix = format!("{}:{}:", client_id, project_id);
        let items = store
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(_, v)| v.clone())
            .collect();
        Ok(items)
    }
}
