use crate::{
    models::{CelestialObject, CreateCelestialRequest},
    repository::CelestialRepository,
};
use shared::error::AppError;
use uuid::Uuid;

#[derive(Clone)]
pub struct CelestialService {
    repo: CelestialRepository,
}

impl CelestialService {
    pub fn new(repo: CelestialRepository) -> Self {
        Self { repo }
    }

    pub async fn add_object(&self, req: CreateCelestialRequest) -> Result<CelestialObject, AppError> {
        if req.name.trim().is_empty() {
            return Err(AppError::BadRequest("Object name cannot be empty".into()));
        }
        if req.min_aperture_mm <= 0 {
            return Err(AppError::BadRequest("Aperture must be positive".into()));
        }
        self.repo.create(req).await
    }

    pub async fn list_objects(&self) -> Result<Vec<CelestialObject>, AppError> {
        self.repo.find_all().await
    }

    pub async fn get_object(&self, id: Uuid) -> Result<CelestialObject, AppError> {
        self.repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Celestial object {id} not found")))
    }
}