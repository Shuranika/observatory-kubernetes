mod config;
mod handlers;
mod models;
mod repository;
mod service;

use axum::{http::StatusCode, routing::get, Json, Router};
use config::Config;
use lapin::{Connection, ConnectionProperties};
use mongodb::{bson::doc, Client as MongoClient};
use repository::NotificationRepository;
use serde_json::{json, Value};
use service::NotificationService;
use shared::telemetry::{init_logging, request_id_layers};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use shared::swagger_ui;

#[derive(OpenApi)]
#[openapi(
    paths(handlers::get_notifications_by_user, handlers::get_all_notifications),
    components(schemas(models::Notification))
)]
struct ApiDoc;

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "notification-service" }))
}

async fn ready(mongo: MongoClient, db_name: String) -> (StatusCode, Json<Value>) {
    match mongo.database(&db_name).run_command(doc! { "ping": 1 }).await {
        Ok(_) => (StatusCode::OK, Json(json!({ "status": "ready" }))),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "mongodb unavailable" })),
        ),
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    init_logging("notification-service");
    let cfg = Config::from_env();

    let mongo_client = MongoClient::with_uri_str(&cfg.mongo_uri)
        .await
        .expect("Failed to connect to MongoDB");

    let repo = NotificationRepository::new(&mongo_client, &cfg.mongo_db_name);
    let service = Arc::new(NotificationService::new(repo));

    // Подключение к RabbitMQ и запуск фонового консьюмера
    let rabbit_conn = Connection::connect(&cfg.rabbitmq_url, ConnectionProperties::default())
        .await
        .expect("Failed to connect to RabbitMQ");
    let rabbit_channel = rabbit_conn
        .create_channel()
        .await
        .expect("Failed to create RabbitMQ channel");

    let consumer_service = service.clone();
    tokio::spawn(async move {
        consumer_service.start_consumer(rabbit_channel).await;
    });

    let (set_req_id, propagate_req_id) = request_id_layers();

    let api = Router::new()
        .route("/notifications", get(handlers::get_all_notifications))
        .route(
            "/notifications/{user_id}",
            get(handlers::get_notifications_by_user),
        )
        .with_state(service);

    let db_name_for_ready = cfg.mongo_db_name.clone();
    let app = Router::new()
        .route("/health", get(health))
        .route(
            "/ready",
            get(move || ready(mongo_client.clone(), db_name_for_ready.clone())),
        )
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