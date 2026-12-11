use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct WeatherCondition {
    pub dome_location: String,
    pub cloud_cover_percent: i32,
    pub seeing_index: i32, // Шкала видимости от 1 до 10
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpsertWeatherRequest {
    pub dome_location: String,
    pub cloud_cover_percent: i32,
    pub seeing_index: i32,
}