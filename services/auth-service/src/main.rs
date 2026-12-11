mod config;
mod handlers;
mod models;
mod repository;
mod service;

use axum::{
    http::StatusCode,
    response::Html,
    routing::{get, post},
    Json, Router,
};
use config::Config;
use repository::AuthRepository;
use serde_json::{json, Value};
use service::AuthService;
use shared::telemetry::{init_logging, request_id_layers};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(handlers::register, handlers::login, handlers::validate),
    components(schemas(
        models::RegisterRequest,
        models::LoginRequest,
        models::AuthResponse,
        models::ValidateResponse
    ))
)]
struct ApiDoc;

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "auth-service" }))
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

async fn swagger_ui() -> Html<&'static str> {
    Html(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Auth Service — Swagger UI</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css" />
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>
    window.onload = () => {
      window.ui = SwaggerUIBundle({
        url: '/api-docs/openapi.json',
        dom_id: '#swagger-ui',
      });
    };
  </script>
</body>
</html>"#,
    )
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    init_logging("auth-service");
    let cfg = Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await
        .expect("Failed to connect to auth_db");

    let repo = AuthRepository::new(pool.clone());
    repo.init_schema().await.expect("Failed to init auth schema");

    let service = Arc::new(AuthService::new(repo, cfg.jwt_secret));
    let (set_req_id, propagate_req_id) = request_id_layers();

    let app = Router::new()
        .route("/health", get(health))
        .route("/ready", get(move || ready(pool.clone())))
        .route("/api-docs/openapi.json", get(|| async { Json(ApiDoc::openapi()) }))
        .route("/docs", get(swagger_ui))
        .route("/docs/", get(swagger_ui))
        .route("/register", post(handlers::register))
        .route("/login", post(handlers::login))
        .route("/validate", get(handlers::validate))
        .with_state(service)
        .layer(TraceLayer::new_for_http())
        .layer(propagate_req_id)
        .layer(set_req_id);

    let addr = format!("0.0.0.0:{}", cfg.port);
    tracing::info!("Listening on {addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}