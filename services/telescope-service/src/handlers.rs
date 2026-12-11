use crate::{
    models::{CreateTelescopeRequest, Telescope},
    service::TelescopeService,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use shared::error::AppError;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/telescopes",
    request_body = CreateTelescopeRequest,
    responses(
        (status = 201, description = "Telescope added", body = Telescope),
        (status = 400, description = "Invalid input")
    ),
    tag = "Telescopes"
)]
pub async fn create_telescope(
    State(service): State<Arc<TelescopeService>>,
    Json(payload): Json<CreateTelescopeRequest>,
) -> Result<(StatusCode, Json<Telescope>), AppError> {
    let created = service.add_telescope(payload).await?;
    tracing::info!(telescope_id = %created.id, name = %created.name, "Telescope registered");
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    get,
    path = "/telescopes",
    responses(
        (status = 200, description = "List all telescopes", body = [Telescope])
    ),
    tag = "Telescopes"
)]
pub async fn get_telescopes(
    State(service): State<Arc<TelescopeService>>,
) -> Result<Json<Vec<Telescope>>, AppError> {
    let list = service.list_telescopes().await?;
    Ok(Json(list))
}

#[utoipa::path(
    get,
    path = "/telescopes/{id}",
    params(("id" = Uuid, Path, description = "Telescope UUID")),
    responses(
        (status = 200, description = "Telescope details", body = Telescope),
        (status = 404, description = "Telescope not found")
    ),
    tag = "Telescopes"
)]
pub async fn get_telescope_by_id(
    State(service): State<Arc<TelescopeService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Telescope>, AppError> {
    let telescope = service.get_telescope(id).await?;
    Ok(Json(telescope))
}

#[utoipa::path(
    patch,
    path = "/telescopes/{id}/reserve",
    params(("id" = Uuid, Path, description = "Telescope UUID")),
    responses(
        (status = 200, description = "Telescope reserved", body = Telescope),
        (status = 400, description = "Telescope already reserved"),
        (status = 404, description = "Telescope not found")
    ),
    tag = "Telescopes"
)]
pub async fn reserve_telescope(
    State(service): State<Arc<TelescopeService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Telescope>, AppError> {
    let reserved = service.reserve_telescope(id).await?;
    tracing::info!(telescope_id = %reserved.id, "Telescope reserved");
    Ok(Json(reserved))
}