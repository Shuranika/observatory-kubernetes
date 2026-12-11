use crate::models::{UpsertWeatherRequest, WeatherCondition};
use shared::error::AppError;
use sqlx::PgPool;

#[derive(Clone)]
pub struct WeatherRepository {
    pool: PgPool,
}

impl WeatherRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn init_schema(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS weather_conditions (
                dome_location VARCHAR(100) PRIMARY KEY,
                cloud_cover_percent INT NOT NULL,
                seeing_index INT NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn upsert(&self, req: UpsertWeatherRequest) -> Result<WeatherCondition, AppError> {
        sqlx::query_as::<_, WeatherCondition>(
            r#"
            INSERT INTO weather_conditions (dome_location, cloud_cover_percent, seeing_index)
            VALUES ($1, $2, $3)
            ON CONFLICT (dome_location) DO UPDATE
            SET cloud_cover_percent = EXCLUDED.cloud_cover_percent,
                seeing_index = EXCLUDED.seeing_index
            RETURNING dome_location, cloud_cover_percent, seeing_index
            "#,
        )
        .bind(req.dome_location)
        .bind(req.cloud_cover_percent)
        .bind(req.seeing_index)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub async fn find_by_location(
        &self,
        location: &str,
    ) -> Result<Option<WeatherCondition>, AppError> {
        sqlx::query_as::<_, WeatherCondition>(
            "SELECT dome_location, cloud_cover_percent, seeing_index FROM weather_conditions WHERE dome_location = $1",
        )
        .bind(location)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }
}