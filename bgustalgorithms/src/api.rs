use crate::algorithms::AlgorithmCatalog;
use crate::store::{AlgorithmConfig, ConfigStore};
use crate::traits::{AlgorithmInput, AlgorithmMetadata, AlgorithmOutput};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde_json::json;
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(Clone)]
pub struct AppState {
    pub catalog: Arc<AlgorithmCatalog>,
    pub store: ConfigStore,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        health_check,
        list_algorithms,
        get_algorithm,
        run_algorithm,
        get_configs,
        set_config
    ),
    components(
        schemas(
            AlgorithmMetadata,
            AlgorithmInput,
            AlgorithmOutput,
            AlgorithmConfig
        )
    ),
    tags(
        (name = "bgustalgorithms", description = "Algorithm forge and execution microservice API")
    )
)]
pub struct ApiDoc;

#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Service health check", body = serde_json::Value)
    )
)]
pub async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "UP",
        "service": "bgustalgorithms",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

#[utoipa::path(
    get,
    path = "/algorithms",
    responses(
        (status = 200, description = "List registered algorithms", body = [AlgorithmMetadata])
    )
)]
pub async fn list_algorithms(State(state): State<AppState>) -> impl IntoResponse {
    let list = state.catalog.list();
    Json(list)
}

#[utoipa::path(
    get,
    path = "/algorithms/{name}",
    responses(
        (status = 200, description = "Get algorithm metadata", body = AlgorithmMetadata),
        (status = 404, description = "Algorithm not found")
    )
)]
pub async fn get_algorithm(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    if let Some(algo) = state.catalog.get(&name) {
        (StatusCode::OK, Json(json!(algo.metadata()))).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("Algorithm '{}' not found", name)})),
        )
            .into_response()
    }
}

#[utoipa::path(
    post,
    path = "/algorithms/{name}/run",
    request_body = AlgorithmInput,
    responses(
        (status = 200, description = "Execution result", body = AlgorithmOutput),
        (status = 404, description = "Algorithm not found"),
        (status = 500, description = "Execution failure")
    )
)]
pub async fn run_algorithm(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(input): Json<AlgorithmInput>,
) -> impl IntoResponse {
    let algo = match state.catalog.get(&name) {
        Some(a) => a,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({"error": format!("Algorithm '{}' not found", name)})),
            )
                .into_response();
        }
    };

    match algo.run(input) {
        Ok(output) => (StatusCode::OK, Json(output)).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": err.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/configs",
    responses(
        (status = 200, description = "List client algorithm configs", body = [AlgorithmConfig])
    )
)]
pub async fn get_configs(State(state): State<AppState>) -> impl IntoResponse {
    match state.store.list("default_client", "default_project").await {
        Ok(configs) => (StatusCode::OK, Json(configs)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/configs",
    request_body = AlgorithmConfig,
    responses(
        (status = 200, description = "Configuration saved successfully")
    )
)]
pub async fn set_config(
    State(state): State<AppState>,
    Json(config): Json<AlgorithmConfig>,
) -> impl IntoResponse {
    match state.store.set(config).await {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({"message": "Configuration stored successfully"})),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/health", get(health_check))
        .route("/algorithms", get(list_algorithms))
        .route("/algorithms/:name", get(get_algorithm))
        .route("/algorithms/:name/run", post(run_algorithm))
        .route("/configs", get(get_configs).post(set_config))
        .with_state(state)
}
