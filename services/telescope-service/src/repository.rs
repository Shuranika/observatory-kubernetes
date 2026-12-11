use crate::models::{CreateTelescopeRequest, Telescope};
use shared::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct TelescopeRepository {
    pool: PgPool,
}

impl TelescopeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn init_schema(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS telescopes (
                id UUID PRIMARY KEY,
                name VARCHAR(120) NOT NULL UNIQUE,
                aperture_mm INT NOT NULL,
                status VARCHAR(32) NOT NULL DEFAULT 'available'
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn create(&self, req: CreateTelescopeRequest) -> Result<Telescope, AppError> {
        let id = Uuid::new_v4();
        sqlx::query_as::<_, Telescope>(
            r#"
            INSERT INTO telescopes (id, name, aperture_mm, status)
            VALUES ($1, $2, $3, 'available')
            RETURNING id, name, aperture_mm, status
            "#,
        )
        .bind(id)
        .bind(req.name)
        .bind(req.aperture_mm)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                AppError::BadRequest("Telescope with this name already exists".into())
            } else {
                AppError::Internal(e.to_string())
            }
        })
    }

    pub async fn find_all(&self) -> Result<Vec<Telescope>, AppError> {
        sqlx::query_as::<_, Telescope>(
            "SELECT id, name, aperture_mm, status FROM telescopes",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Telescope>, AppError> {
        sqlx::query_as::<_, Telescope>(
            "SELECT id, name, aperture_mm, status FROM telescopes WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub async fn update_status(&self, id: Uuid, status: &str) -> Result<Telescope, AppError> {
        sqlx::query_as::<_, Telescope>(
            r#"
            UPDATE telescopes
            SET status = $1
            WHERE id = $2
            RETURNING id, name, aperture_mm, status
            "#,
        )
        .bind(status)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }
}