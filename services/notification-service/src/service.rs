use crate::{models::Notification, repository::NotificationRepository};
use chrono::Utc;
use futures_util::StreamExt;
use lapin::{
    options::{BasicAckOptions, BasicConsumeOptions, QueueDeclareOptions},
    types::FieldTable,
    Channel,
};
use shared::{error::AppError, events::BookingConfirmedEvent};
use uuid::Uuid;

#[derive(Clone)]
pub struct NotificationService {
    repo: NotificationRepository,
}

impl NotificationService {
    pub fn new(repo: NotificationRepository) -> Self {
        Self { repo }
    }

    pub async fn process_booking_event(&self, event: BookingConfirmedEvent) -> Result<(), AppError> {
        let notification = Notification {
            id: Uuid::new_v4(),
            booking_id: event.booking_id,
            user_id: event.user_id,
            title: format!("Observation Session Confirmed: {}", event.target_object),
            message: format!(
                "Telescope '{}' is reserved for {}. Pointing coordinates: {}. Please arrive 15 minutes before {} UTC for dome acclimatization.",
                event.telescope_name,
                event.target_object,
                event.coordinates,
                event.scheduled_at.format("%Y-%m-%d %H:%M")
            ),
            created_at: Utc::now(),
        };

        self.repo.insert(notification).await?;
        tracing::info!(
            booking_id = %event.booking_id,
            user_id = %event.user_id,
            "Saved observation guide notification to MongoDB"
        );
        Ok(())
    }

    pub async fn get_user_notifications(&self, user_id: Uuid) -> Result<Vec<Notification>, AppError> {
        self.repo.find_by_user(user_id).await
    }

    pub async fn get_all_notifications(&self) -> Result<Vec<Notification>, AppError> {
        self.repo.find_all().await
    }

    pub async fn start_consumer(&self, channel: Channel) {
        if let Err(e) = channel
            .queue_declare(
                "booking_events",
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await
        {
            tracing::error!(error = %e, "Failed to declare booking_events queue");
            return;
        }

        let mut consumer = match channel
            .basic_consume(
                "booking_events",
                "notification-service-consumer",
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await
        {
            Ok(c) => c,
            Err(e) => {
                tracing::error!(error = %e, "Failed to start RabbitMQ consumer");
                return;
            }
        };

        tracing::info!("RabbitMQ consumer started, listening to 'booking_events'");

        while let Some(delivery_result) = consumer.next().await {
            match delivery_result {
                Ok(delivery) => {
                    match serde_json::from_slice::<BookingConfirmedEvent>(&delivery.data) {
                        Ok(event) => {
                            if let Err(err) = self.process_booking_event(event).await {
                                tracing::error!(error = %err, "Error saving notification");
                            }
                        }
                        Err(err) => {
                            tracing::error!(error = %err, "Failed to deserialize BookingConfirmedEvent");
                        }
                    }
                    let _ = delivery.ack(BasicAckOptions::default()).await;
                }
                Err(err) => {
                    tracing::error!(error = %err, "RabbitMQ delivery error");
                }
            }
        }
    }
}