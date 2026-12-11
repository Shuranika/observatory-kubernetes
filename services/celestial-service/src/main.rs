mod config;
mod handlers;
mod models;
mod repository;
mod service;

use axum::{routing::get, Json, Router};
use config::Config;
use repository::CelestialRepository;
use service::CelestialService;
use shared::{
    health::health_router,
    telemetry::{init_logging, request_id_layers},
};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use shared::swagger_ui;

#[derive(OpenApi)]
#[openapi(
    paths(handlers::create_object, handlers::get_objects, handlers::get_object_by_id),
    components(schemas(models::CelestialObject, models::CreateCelestialRequest))
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    init_logging("celestial-service");
    let cfg = Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await
        .expect("Failed to connect to celestial_db");

    let repo = CelestialRepository::new(pool);
    repo.init_schema().await.expect("Failed to init schema");

    // Dependency Injection: Repository -> Service -> State
    let service = Arc::new(CelestialService::new(repo));
    let (set_req_id, propagate_req_id) = request_id_layers();

    let api = Router::new()
        .route(
            "/objects",
            get(handlers::get_objects).post(handlers::create_object),
        )
        .route("/objects/{id}", get(handlers::get_object_by_id))
        .with_state(service);

    let app = Router::new()
        .merge(health_router())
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