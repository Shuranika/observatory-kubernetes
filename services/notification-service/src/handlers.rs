use crate::{models::Notification, service::NotificationService};
use axum::{
    extract::{Path, State},
    Json,
};
use shared::error::AppError;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/notifications/{user_id}",
    params(("user_id" = Uuid, Path, description = "User UUID")),
    responses(
        (status = 200, description = "Notifications for specific user", body = [Notification])
    ),
    tag = "Notifications"
)]
pub async fn get_notifications_by_user(
    State(service): State<Arc<NotificationService>>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<Vec<Notification>>, AppError> {
    let items = service.get_user_notifications(user_id).await?;
    Ok(Json(items))
}

#[utoipa::path(
    get,
    path = "/notifications",
    responses(
        (status = 200, description = "All stored notifications", body = [Notification])
    ),
    tag = "Notifications"
)]
pub async fn get_all_notifications(
    State(service): State<Arc<NotificationService>>,
) -> Result<Json<Vec<Notification>>, AppError> {
    let items = service.get_all_notifications().await?;
    Ok(Json(items))
}