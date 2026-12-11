use crate::models::Booking;
use chrono::{DateTime, Utc};
use shared::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct BookingRepository {
    pool: PgPool,
}

impl BookingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn init_schema(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS bookings (
                id UUID PRIMARY KEY,
                user_id UUID NOT NULL,
                telescope_id UUID NOT NULL,
                celestial_object_id UUID NOT NULL,
                dome_location VARCHAR(100) NOT NULL,
                scheduled_at TIMESTAMPTZ NOT NULL,
                status VARCHAR(32) NOT NULL DEFAULT 'confirmed'
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        telescope_id: Uuid,
        celestial_object_id: Uuid,
        dome_location: &str,
        scheduled_at: DateTime<Utc>,
    ) -> Result<Booking, AppError> {
        let id = Uuid::new_v4();
        sqlx::query_as::<_, Booking>(
            r#"
            INSERT INTO bookings (id, user_id, telescope_id, celestial_object_id, dome_location, scheduled_at, status)
            VALUES ($1, $2, $3, $4, $5, $6, 'confirmed')
            RETURNING id, user_id, telescope_id, celestial_object_id, dome_location, scheduled_at, status
            "#,
        )
        .bind(id)
        .bind(user_id)
        .bind(telescope_id)
        .bind(celestial_object_id)
        .bind(dome_location)
        .bind(scheduled_at)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub async fn find_all(&self) -> Result<Vec<Booking>, AppError> {
        sqlx::query_as::<_, Booking>(
            "SELECT id, user_id, telescope_id, celestial_object_id, dome_location, scheduled_at, status FROM bookings",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }
}