use crate::models::Notification;
use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, Uuid as BsonUuid},
    Client, Collection,
};
use shared::error::AppError;
use uuid::Uuid;

#[derive(Clone)]
pub struct NotificationRepository {
    collection: Collection<Notification>,
}

impl NotificationRepository {
    pub fn new(client: &Client, db_name: &str) -> Self {
        let collection = client.database(db_name).collection::<Notification>("notifications");
        Self { collection }
    }

    pub async fn insert(&self, notification: Notification) -> Result<(), AppError> {
        self.collection
            .insert_one(notification)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

pub async fn find_by_user(&self, user_id: Uuid) -> Result<Vec<Notification>, AppError> {
        let all = self.find_all().await?;
        Ok(all.into_iter().filter(|n| n.user_id == user_id).collect())
    }

    pub async fn find_all(&self) -> Result<Vec<Notification>, AppError> {
        let cursor = self
            .collection
            .find(doc! {})
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        cursor
            .try_collect()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }
}