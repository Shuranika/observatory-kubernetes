mod config;
mod handlers;
mod models;
mod repository;
mod service;

use axum::{http::StatusCode, routing::get, Json, Router};
use config::Config;
use lapin::{Connection, ConnectionProperties};
use repository::BookingRepository;
use serde_json::{json, Value};
use service::BookingService;
use shared::telemetry::{init_logging, request_id_layers};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use shared::swagger_ui;

#[derive(OpenApi)]
#[openapi(
    paths(handlers::create_booking, handlers::get_bookings),
    components(schemas(models::Booking, models::CreateBookingRequest))
)]
struct ApiDoc;

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "booking-service" }))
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
    init_logging("booking-service");
    let cfg = Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await
        .expect("Failed to connect to bookings_db");

    let repo = BookingRepository::new(pool.clone());
    repo.init_schema()
        .await
        .expect("Failed to init bookings schema");

    // Подключение к RabbitMQ
    let rabbit_conn = Connection::connect(&cfg.rabbitmq_url, ConnectionProperties::default())
        .await
        .expect("Failed to connect to RabbitMQ");
    let rabbit_channel = rabbit_conn
        .create_channel()
        .await
        .expect("Failed to create RabbitMQ channel");

    let service = Arc::new(BookingService::new(repo, rabbit_channel, cfg.clone()));
    let (set_req_id, propagate_req_id) = request_id_layers();

    let api = Router::new()
        .route(
            "/bookings",
            get(handlers::get_bookings).post(handlers::create_booking),
        )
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