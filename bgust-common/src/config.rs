use std::path::PathBuf;
use tower_http::cors::{CorsLayer, Any};

pub fn env_or_panic(key: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| {
        panic!("{} must be set in production", key)
    })
}

pub fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

pub fn models_dir() -> PathBuf {
    let dir = std::env::var("MODELS_DIR").unwrap_or_else(|_| "./models".to_string());
    let path = PathBuf::from(dir);
    if !path.exists() {
        std::fs::create_dir_all(&path).ok();
    }
    path
}

pub fn data_dir() -> PathBuf {
    let dir = std::env::var("DATA_DIR").unwrap_or_else(|_| "./data".to_string());
    let path = PathBuf::from(dir);
    if !path.exists() {
        std::fs::create_dir_all(&path).ok();
    }
    path
}

pub fn resolve_model_path(relative: &str) -> PathBuf {
    models_dir().join(relative)
}

pub fn resolve_data_path(relative: &str) -> PathBuf {
    data_dir().join(relative)
}

pub fn surreal_endpoint() -> String {
    env_or("SURREALDB_ENDPOINT", "127.0.0.1:8001")
}

pub fn surreal_user() -> String {
    env_or("SURREALDB_USER", "root")
}

pub fn surreal_pass() -> String {
    env_or("SURREALDB_PASS", "root")
}

pub fn surreal_namespace() -> String {
    env_or("SURREALDB_NS", "bgust")
}

pub fn surreal_database() -> String {
    env_or("SURREALDB_DB", "ecosystem")
}

pub fn redpanda_endpoint() -> String {
    env_or("REDPANDA_ENDPOINT", "localhost:9094")
}

pub fn minio_endpoint() -> String {
    env_or("MINIO_ENDPOINT", "http://localhost:9000")
}

pub fn minio_access_key() -> String {
    env_or("MINIO_ACCESS_KEY", "minioadmin")
}

pub fn minio_secret_key() -> String {
    env_or("MINIO_SECRET_KEY", "minioadmin")
}

pub fn mlflow_endpoint() -> String {
    env_or("MLFLOW_ENDPOINT", "http://localhost:5000")
}

pub fn allowed_origins() -> Vec<String> {
    let raw = env_or("ALLOWED_ORIGINS", "http://localhost:3000");
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn service_api_key() -> Option<String> {
    std::env::var("SERVICE_API_KEY").ok()
}

pub fn danger_accept_invalid_certs() -> bool {
    let val = env_or("DANGER_ACCEPT_INVALID_CERTS", "false");
    val == "true" || val == "1"
}

pub fn tls_config() -> Option<(String, String)> {
    let cert = std::env::var("TLS_CERT_PATH").ok()?;
    let key = std::env::var("TLS_KEY_PATH").ok()?;
    Some((cert, key))
}

pub fn aes_encryption_key() -> String {
    env_or("AES_ENCRYPTION_KEY", "0000000000000000000000000000000000000000000000000000000000000000")
}

pub fn cors_layer() -> CorsLayer {
    let origins = allowed_origins();
    if origins.is_empty() || origins == vec!["*"] {
        CorsLayer::permissive()
    } else {
        let mut layer = CorsLayer::new()
            .allow_methods(Any)
            .allow_headers(Any);
        for origin in &origins {
            if origin == "*" {
                return CorsLayer::permissive();
            }
        }
        let origins: Vec<axum::http::HeaderValue> = origins.iter()
            .filter_map(|o| o.parse().ok())
            .collect();
        if !origins.is_empty() {
            layer = layer.allow_origin(origins);
        }
        layer
    }
}
