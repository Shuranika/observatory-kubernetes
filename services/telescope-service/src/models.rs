use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Telescope {
    pub id: Uuid,
    pub name: String,
    pub aperture_mm: i32,
    pub status: String, // "available" или "reserved"
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTelescopeRequest {
    pub name: String,
    pub aperture_mm: i32,
}