use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Booking {
    pub id: Uuid,
    pub user_id: Uuid,
    pub telescope_id: Uuid,
    pub celestial_object_id: Uuid,
    pub dome_location: String,
    pub scheduled_at: DateTime<Utc>,
    pub status: String, // "confirmed"
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateBookingRequest {
    pub telescope_id: Uuid,
    pub celestial_object_id: Uuid,
    pub dome_location: String,
    pub scheduled_at: DateTime<Utc>,
}

// DTO для ответов от соседних микросервисов
#[derive(Debug, Deserialize)]
pub struct AuthValidateDto {
    pub valid: bool,
    pub user_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct CelestialObjectDto {
    pub id: Uuid,
    pub name: String,
    pub coordinates: String,
    pub min_aperture_mm: i32,
}

#[derive(Debug, Deserialize)]
pub struct WeatherConditionDto {
    pub dome_location: String,
    pub cloud_cover_percent: i32,
}

#[derive(Debug, Deserialize)]
pub struct TelescopeDto {
    pub id: Uuid,
    pub name: String,
    pub aperture_mm: i32,
    pub status: String,
}