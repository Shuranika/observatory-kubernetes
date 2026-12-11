use crate::{
    models::{CelestialObject, CreateCelestialRequest},
    service::CelestialService,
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
    path = "/objects",
    request_body = CreateCelestialRequest,
    responses(
        (status = 201, description = "Celestial object created", body = CelestialObject),
        (status = 400, description = "Invalid input")
    ),
    tag = "Celestial Catalog"
)]
pub async fn create_object(
    State(service): State<Arc<CelestialService>>,
    Json(payload): Json<CreateCelestialRequest>,
) -> Result<(StatusCode, Json<CelestialObject>), AppError> {
    let created = service.add_object(payload).await?;
    tracing::info!(object_id = %created.id, name = %created.name, "Created celestial object");
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    get,
    path = "/objects",
    responses(
        (status = 200, description = "List all celestial objects", body = [CelestialObject])
    ),
    tag = "Celestial Catalog"
)]
pub async fn get_objects(
    State(service): State<Arc<CelestialService>>,
) -> Result<Json<Vec<CelestialObject>>, AppError> {
    let list = service.list_objects().await?;
    Ok(Json(list))
}

#[utoipa::path(
    get,
    path = "/objects/{id}",
    params(("id" = Uuid, Path, description = "Celestial object UUID")),
    responses(
        (status = 200, description = "Object details", body = CelestialObject),
        (status = 404, description = "Object not found")
    ),
    tag = "Celestial Catalog"
)]
pub async fn get_object_by_id(
    State(service): State<Arc<CelestialService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<CelestialObject>, AppError> {
    let obj = service.get_object(id).await?;
    Ok(Json(obj))
}