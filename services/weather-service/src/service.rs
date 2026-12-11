use crate::{
    models::{UpsertWeatherRequest, WeatherCondition},
    repository::WeatherRepository,
};
use shared::error::AppError;

#[derive(Clone)]
pub struct WeatherService {
    repo: WeatherRepository,
}

impl WeatherService {
    pub fn new(repo: WeatherRepository) -> Self {
        Self { repo }
    }

    pub async fn set_weather(
        &self,
        req: UpsertWeatherRequest,
    ) -> Result<WeatherCondition, AppError> {
        if req.dome_location.trim().is_empty() {
            return Err(AppError::BadRequest("Dome location cannot be empty".into()));
        }
        if !(0..=100).contains(&req.cloud_cover_percent) {
            return Err(AppError::BadRequest(
                "Cloud cover must be between 0 and 100 percent".into(),
            ));
        }
        if !(1..=10).contains(&req.seeing_index) {
            return Err(AppError::BadRequest(
                "Seeing index must be between 1 and 10".into(),
            ));
        }
        self.repo.upsert(req).await
    }

    pub async fn get_weather(&self, location: &str) -> Result<WeatherCondition, AppError> {
        self.repo
            .find_by_location(location)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("No weather data for location '{location}'")))
    }
}