mod config;
mod handlers;
mod models;
mod repository;
mod service;

use axum::{
    http::StatusCode,
    routing::{get, patch},
    Json, Router,
};
use config::Config;
use repository::TelescopeRepository;
use serde_json::{json, Value};
use service::TelescopeService;
use shared::telemetry::{init_logging, request_id_layers};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use shared::swagger_ui;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::create_telescope,
        handlers::get_telescopes,
        handlers::get_telescope_by_id,
        handlers::reserve_telescope
    ),
    components(schemas(models::Telescope, models::CreateTelescopeRequest))
)]
struct ApiDoc;

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "telescope-service" }))
}

async fn ready(pool: PgPool) -> (StatusCode, Json<Value>) {
    match sqlx::query("SELECT 1").execute(&pool).await {
        Ok(_) => (StatusCode::OK, Json(json!({ "status": "ready" }))),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "database unavailable" })),
        ),
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    init_logging("telescope-service");
    let cfg = Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await
        .expect("Failed to connect to telescopes_db");

    let repo = TelescopeRepository::new(pool.clone());
    repo.init_schema()
        .await
        .expect("Failed to init telescopes schema");

    let service = Arc::new(TelescopeService::new(repo));
    let (set_req_id, propagate_req_id) = request_id_layers();

    let api = Router::new()
        .route(
            "/telescopes",
            get(handlers::get_telescopes).post(handlers::create_telescope),
        )
        .route("/telescopes/{id}", get(handlers::get_telescope_by_id))
        .route("/telescopes/{id}/reserve", patch(handlers::reserve_telescope))
        .with_state(service);

    let app = Router::new()
        .route("/health", get(health))
        .route("/ready", get(move || ready(pool.clone())))
        .route("/api-docs/openapi.json", get(|| async { Json(ApiDoc::openapi()) }))
        .route("/docs", get(swagger_ui))
        .route("/docs/", get(swagger_ui))
        .merge(api)
        .layer(TraceLayer::new_for_http())
        .layer(propagate_req_id)
        .layer(set_req_id);

    let addr = format!("0.0.0.0:{}", cfg.port);
    tracing::info!("Listening on {addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}