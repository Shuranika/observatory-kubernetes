use crate::{
    models::{UpsertWeatherRequest, WeatherCondition},
    service::WeatherService,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use shared::error::AppError;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/weather",
    request_body = UpsertWeatherRequest,
    responses(
        (status = 200, description = "Weather conditions updated", body = WeatherCondition),
        (status = 400, description = "Invalid weather parameters")
    ),
    tag = "Weather"
)]
pub async fn upsert_weather(
    State(service): State<Arc<WeatherService>>,
    Json(payload): Json<UpsertWeatherRequest>,
) -> Result<(StatusCode, Json<WeatherCondition>), AppError> {
    let weather = service.set_weather(payload).await?;
    tracing::info!(
        location = %weather.dome_location,
        clouds = weather.cloud_cover_percent,
        "Weather conditions updated"
    );
    Ok((StatusCode::OK, Json(weather)))
}

#[utoipa::path(
    get,
    path = "/weather/{location}",
    params(("location" = String, Path, description = "Observatory dome location (e.g. Dome-A)")),
    responses(
        (status = 200, description = "Current weather for location", body = WeatherCondition),
        (status = 404, description = "Location not found")
    ),
    tag = "Weather"
)]
pub async fn get_weather(
    State(service): State<Arc<WeatherService>>,
    Path(location): Path<String>,
) -> Result<Json<WeatherCondition>, AppError> {
    let weather = service.get_weather(&location).await?;
    Ok(Json(weather))
}