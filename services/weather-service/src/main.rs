mod config;
mod handlers;
mod models;
mod repository;
mod service;

use axum::{
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use config::Config;
use repository::WeatherRepository;
use serde_json::{json, Value};
use service::WeatherService;
use shared::telemetry::{init_logging, request_id_layers};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use shared::swagger_ui;

#[derive(OpenApi)]
#[openapi(
    paths(handlers::upsert_weather, handlers::get_weather),
    components(schemas(models::WeatherCondition, models::UpsertWeatherRequest))
)]
struct ApiDoc;

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "weather-service" }))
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
    init_logging("weather-service");
    let cfg = Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await
        .expect("Failed to connect to weather_db");

    let repo = WeatherRepository::new(pool.clone());
    repo.init_schema()
        .await
        .expect("Failed to init weather schema");

    let service = Arc::new(WeatherService::new(repo));
    let (set_req_id, propagate_req_id) = request_id_layers();

    let api = Router::new()
        .route("/weather", post(handlers::upsert_weather))
        .route("/weather/{location}", get(handlers::get_weather))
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