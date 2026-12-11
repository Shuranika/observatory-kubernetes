use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct CelestialObject {
    pub id: Uuid,
    pub name: String,
    pub object_type: String,
    pub coordinates: String,
    pub min_aperture_mm: i32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateCelestialRequest {
    pub name: String,
    pub object_type: String,
    pub coordinates: String,
    pub min_aperture_mm: i32,
}