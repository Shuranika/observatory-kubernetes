use crate::models::{CelestialObject, CreateCelestialRequest};
use shared::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct CelestialRepository {
    pool: PgPool,
}

impl CelestialRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn init_schema(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS celestial_objects (
                id UUID PRIMARY KEY,
                name VARCHAR(120) NOT NULL UNIQUE,
                object_type VARCHAR(50) NOT NULL,
                coordinates VARCHAR(120) NOT NULL,
                min_aperture_mm INT NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn create(&self, req: CreateCelestialRequest) -> Result<CelestialObject, AppError> {
        let id = Uuid::new_v4();
        sqlx::query_as::<_, CelestialObject>(
            r#"
            INSERT INTO celestial_objects (id, name, object_type, coordinates, min_aperture_mm)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, name, object_type, coordinates, min_aperture_mm
            "#,
        )
        .bind(id)
        .bind(req.name)
        .bind(req.object_type)
        .bind(req.coordinates)
        .bind(req.min_aperture_mm)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub async fn find_all(&self) -> Result<Vec<CelestialObject>, AppError> {
        sqlx::query_as::<_, CelestialObject>(
            "SELECT id, name, object_type, coordinates, min_aperture_mm FROM celestial_objects",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<CelestialObject>, AppError> {
        sqlx::query_as::<_, CelestialObject>(
            "SELECT id, name, object_type, coordinates, min_aperture_mm FROM celestial_objects WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }
}