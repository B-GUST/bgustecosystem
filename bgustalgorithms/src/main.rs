use anyhow::Result;
use bgust_common::registry::{bind_available, RegistryStore, ServiceRegistration};
use bgustalgorithms::algorithms::AlgorithmCatalog;
use bgustalgorithms::api::{create_router, AppState};
use bgustalgorithms::store::ConfigStore;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,bgustalgorithms=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let preferred_port: u16 = std::env::var("BGUST_ALGORITHMS_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8088);

    let port = bind_available(preferred_port, 20);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    let catalog = Arc::new(AlgorithmCatalog::new());
    let store = ConfigStore::new();
    let state = AppState { catalog, store };

    let app = create_router(state);

    // Auto-registration in ecosystem registry
    let registration = ServiceRegistration {
        name: "bgustalgorithms".to_string(),
        base_url: format!("http://127.0.0.1:{}", port),
        health_path: "/health".to_string(),
        openapi_path: "/docs".to_string(),
        description: "Algorithm forge and multi-tenant execution microservice".to_string(),
        tags: vec!["algorithms".to_string(), "forge".to_string(), "axum".to_string()],
        pid: Some(std::process::id()),
        started_at: chrono::Utc::now().to_rfc3339(),
    };

    let registry_store = RegistryStore::default();
    if let Err(e) = registry_store.register(registration) {
        tracing::warn!("Failed to auto-register bgustalgorithms service: {}", e);
    } else {
        tracing::info!("Registered bgustalgorithms in ecosystem registry store");
    }

    tracing::info!("Starting bgustalgorithms server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
