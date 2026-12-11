use crate::{
    models::{CreateTelescopeRequest, Telescope},
    repository::TelescopeRepository,
};
use shared::error::AppError;
use uuid::Uuid;

#[derive(Clone)]
pub struct TelescopeService {
    repo: TelescopeRepository,
}

impl TelescopeService {
    pub fn new(repo: TelescopeRepository) -> Self {
        Self { repo }
    }

    pub async fn add_telescope(&self, req: CreateTelescopeRequest) -> Result<Telescope, AppError> {
        if req.name.trim().is_empty() {
            return Err(AppError::BadRequest("Telescope name cannot be empty".into()));
        }
        if req.aperture_mm <= 0 {
            return Err(AppError::BadRequest("Aperture must be positive".into()));
        }
        self.repo.create(req).await
    }

    pub async fn list_telescopes(&self) -> Result<Vec<Telescope>, AppError> {
        self.repo.find_all().await
    }

    pub async fn get_telescope(&self, id: Uuid) -> Result<Telescope, AppError> {
        self.repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Telescope {id} not found")))
    }

    pub async fn reserve_telescope(&self, id: Uuid) -> Result<Telescope, AppError> {
        let telescope = self.get_telescope(id).await?;
        if telescope.status != "available" {
            return Err(AppError::BadRequest(format!(
                "Telescope '{}' is already reserved",
                telescope.name
            )));
        }
        self.repo.update_status(id, "reserved").await
    }
}