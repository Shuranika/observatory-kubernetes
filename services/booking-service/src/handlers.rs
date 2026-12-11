use crate::{
    models::{Booking, CreateBookingRequest},
    service::BookingService,
};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use shared::error::AppError;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/bookings",
    request_body = CreateBookingRequest,
    params(
        ("Authorization" = String, Header, description = "Bearer JWT token from auth-service")
    ),
    responses(
        (status = 201, description = "Observation session booked", body = Booking),
        (status = 400, description = "Bad weather, small aperture, or telescope unavailable"),
        (status = 401, description = "Unauthorized"),
        (status = 503, description = "Dependent microservice unavailable")
    ),
    tag = "Bookings"
)]
pub async fn create_booking(
    State(service): State<Arc<BookingService>>,
    headers: HeaderMap,
    Json(payload): Json<CreateBookingRequest>,
) -> Result<(StatusCode, Json<Booking>), AppError> {
    let auth_header = headers.get("Authorization").and_then(|v| v.to_str().ok());
    let request_id = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");

    let booking = service
        .create_booking(auth_header, request_id, payload)
        .await?;
    tracing::info!(booking_id = %booking.id, "Booking successfully confirmed");
    Ok((StatusCode::CREATED, Json(booking)))
}

#[utoipa::path(
    get,
    path = "/bookings",
    responses(
        (status = 200, description = "List all bookings", body = [Booking])
    ),
    tag = "Bookings"
)]
pub async fn get_bookings(
    State(service): State<Arc<BookingService>>,
) -> Result<Json<Vec<Booking>>, AppError> {
    let list = service.list_bookings().await?;
    Ok(Json(list))
}