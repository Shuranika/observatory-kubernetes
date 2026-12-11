use axum::{http::StatusCode, routing::get, Json, Router};
use serde_json::{json, Value};

pub fn health_router() -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
}

async fn health_check() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

async fn readiness_check() -> (StatusCode, Json<Value>) {
    // В конкретных сервисах сюда можно добавить пинг БД
    (StatusCode::OK, Json(json!({ "status": "ready" })))
}