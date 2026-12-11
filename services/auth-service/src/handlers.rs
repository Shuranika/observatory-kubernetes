use crate::{
    models::{AuthResponse, LoginRequest, RegisterRequest, ValidateResponse},
    service::AuthService,
};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use shared::error::AppError;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered", body = AuthResponse),
        (status = 400, description = "Validation or duplicate error")
    ),
    tag = "Auth"
)]
pub async fn register(
    State(service): State<Arc<AuthService>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let res = service.register(payload).await?;
    tracing::info!(user_id = %res.user_id, email = %res.email, "User registered");
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(
    post,
    path = "/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse),
        (status = 401, description = "Invalid credentials")
    ),
    tag = "Auth"
)]
pub async fn login(
    State(service): State<Arc<AuthService>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let res = service.login(payload).await?;
    tracing::info!(user_id = %res.user_id, "User logged in");
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/validate",
    responses(
        (status = 200, description = "Token is valid", body = ValidateResponse),
        (status = 401, description = "Invalid or missing Bearer token")
    ),
    tag = "Auth"
)]
pub async fn validate(
    State(service): State<Arc<AuthService>>,
    headers: HeaderMap,
) -> Result<Json<ValidateResponse>, AppError> {
    let auth_header = headers.get("Authorization").and_then(|v| v.to_str().ok());
    let res = service.validate_token(auth_header)?;
    Ok(Json(res))
}