use crate::{
    config::Config,
    models::{
        AuthValidateDto, Booking, CelestialObjectDto, CreateBookingRequest, TelescopeDto,
        WeatherConditionDto,
    },
    repository::BookingRepository,
};
use lapin::{
    options::{BasicPublishOptions, QueueDeclareOptions},
    types::FieldTable,
    BasicProperties, Channel,
};
use reqwest::{Client, StatusCode};
use shared::{error::AppError, events::BookingConfirmedEvent};
use std::time::Duration;
use uuid::Uuid;

#[derive(Clone)]
pub struct BookingService {
    repo: BookingRepository,
    http: Client,
    rabbit_channel: Channel,
    cfg: Config,
}

impl BookingService {
    pub fn new(repo: BookingRepository, rabbit_channel: Channel, cfg: Config) -> Self {
        // Жёсткий таймаут 3 секунды для защиты от зависания соседних сервисов
        let http = Client::builder()
            .timeout(Duration::from_secs(3))
            .build()
            .expect("Failed to build HTTP client");

        Self {
            repo,
            http,
            rabbit_channel,
            cfg,
        }
    }

    pub async fn create_booking(
        &self,
        auth_header: Option<&str>,
        request_id: &str,
        req: CreateBookingRequest,
    ) -> Result<Booking, AppError> {
        let token = auth_header.ok_or(AppError::Unauthorized)?;

        // 1. Проверяем JWT через auth-service
        let auth_res = self
            .http
            .get(format!("{}/validate", self.cfg.auth_service_url))
            .header("Authorization", token)
            .header("x-request-id", request_id)
            .send()
            .await
            .map_err(|_| AppError::ServiceUnavailable)?;

        if auth_res.status() == StatusCode::UNAUTHORIZED {
            return Err(AppError::Unauthorized);
        }
        if !auth_res.status().is_success() {
            return Err(AppError::ServiceUnavailable);
        }
        let auth_data: AuthValidateDto = auth_res
            .json()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        if !auth_data.valid {
            return Err(AppError::Unauthorized);
        }

        // 2. Запрашиваем небесный объект у celestial-service
        let cel_res = self
            .http
            .get(format!(
                "{}/objects/{}",
                self.cfg.celestial_service_url, req.celestial_object_id
            ))
            .header("x-request-id", request_id)
            .send()
            .await
            .map_err(|_| AppError::ServiceUnavailable)?;

        if cel_res.status() == StatusCode::NOT_FOUND {
            return Err(AppError::NotFound("Celestial object not found".into()));
        }
        if !cel_res.status().is_success() {
            return Err(AppError::ServiceUnavailable);
        }
        let celestial: CelestialObjectDto = cel_res
            .json()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        // 3. Проверяем погоду в куполе через weather-service
        let weather_res = self
            .http
            .get(format!(
                "{}/weather/{}",
                self.cfg.weather_service_url, req.dome_location
            ))
            .header("x-request-id", request_id)
            .send()
            .await
            .map_err(|_| AppError::ServiceUnavailable)?;

        if weather_res.status() == StatusCode::NOT_FOUND {
            return Err(AppError::BadRequest(format!(
                "No weather report available for dome '{}'",
                req.dome_location
            )));
        }
        if !weather_res.status().is_success() {
            return Err(AppError::ServiceUnavailable);
        }
        let weather: WeatherConditionDto = weather_res
            .json()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        if weather.cloud_cover_percent > 75 {
            return Err(AppError::BadRequest(format!(
                "Unfavorable weather at {}: cloud cover is {}% (max 75%)",
                weather.dome_location, weather.cloud_cover_percent
            )));
        }

        // 4. Проверяем телескоп по апертуре и статусу в telescope-service
        let tel_res = self
            .http
            .get(format!(
                "{}/telescopes/{}",
                self.cfg.telescope_service_url, req.telescope_id
            ))
            .header("x-request-id", request_id)
            .send()
            .await
            .map_err(|_| AppError::ServiceUnavailable)?;

        if tel_res.status() == StatusCode::NOT_FOUND {
            return Err(AppError::NotFound("Telescope not found".into()));
        }
        if !tel_res.status().is_success() {
            return Err(AppError::ServiceUnavailable);
        }
        let telescope: TelescopeDto = tel_res
            .json()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        if telescope.status != "available" {
            return Err(AppError::BadRequest(format!(
                "Telescope '{}' is already reserved",
                telescope.name
            )));
        }
        if telescope.aperture_mm < celestial.min_aperture_mm {
            return Err(AppError::BadRequest(format!(
                "Telescope aperture ({}mm) is too small for {} (requires {}mm)",
                telescope.aperture_mm, celestial.name, celestial.min_aperture_mm
            )));
        }

        // 5. Бронируем телескоп (PATCH /telescopes/{id}/reserve)
        let reserve_res = self
            .http
            .patch(format!(
                "{}/telescopes/{}/reserve",
                self.cfg.telescope_service_url, req.telescope_id
            ))
            .header("x-request-id", request_id)
            .send()
            .await
            .map_err(|_| AppError::ServiceUnavailable)?;

        if !reserve_res.status().is_success() {
            return Err(AppError::BadRequest(
                "Failed to reserve telescope slot".into(),
            ));
        }

        // 6. Сохраняем бронь в bookings_db
        let booking = self
            .repo
            .create(
                auth_data.user_id,
                req.telescope_id,
                req.celestial_object_id,
                &req.dome_location,
                req.scheduled_at,
            )
            .await?;

        // 7. Асинхронно публикуем событие в RabbitMQ (очередь booking_events)
        let event = BookingConfirmedEvent {
            event_id: Uuid::new_v4(),
            booking_id: booking.id,
            user_id: booking.user_id,
            telescope_name: telescope.name,
            target_object: celestial.name,
            coordinates: celestial.coordinates,
            scheduled_at: booking.scheduled_at,
        };

        if let Err(err) = self.publish_booking_event(&event).await {
            tracing::error!(error = %err, booking_id = %booking.id, "Failed to publish event to RabbitMQ");
        }

        Ok(booking)
    }

    async fn publish_booking_event(&self, event: &BookingConfirmedEvent) -> Result<(), lapin::Error> {
        self.rabbit_channel
            .queue_declare(
                "booking_events",
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await?;

        let payload = serde_json::to_vec(event).unwrap_or_default();
        self.rabbit_channel
            .basic_publish(
                "",
                "booking_events",
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default().with_delivery_mode(2), // persistent message
            )
            .await?
            .await?;

        tracing::info!(booking_id = %event.booking_id, "Published BookingConfirmedEvent to RabbitMQ");
        Ok(())
    }

    pub async fn list_bookings(&self) -> Result<Vec<Booking>, AppError> {
        self.repo.find_all().await
    }
}
