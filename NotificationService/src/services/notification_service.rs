use crate::{
    repositories::notification_repository::NotificationRepository,
    models::notification::{Notification, CreateNotification, NotificationChannel },
};

use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct NotificationService {
    notification_repository: Arc<NotificationRepository>,
}

impl NotificationService {
    pub fn new(notification_repository: Arc<NotificationRepository>) -> Self {
        Self { notification_repository }
    }

    /// Creates a notification and triggers the sending process.
    pub async fn create_notification(
        &self,
        new_notification: CreateNotification,
    ) -> Result<Notification, String> {
        // --- Business logic would go here ---
        // For example, validate the recipient's email format.
        if new_notification.recipient.is_empty() {
            return Err("Recipient cannot be empty".to_string());
        }

        // Persist the notification to the database via the repository.
        let created_notification = self
            .notification_repository
            .create(&new_notification)
            .await
            .map_err(|e| e.to_string())?;

        // --- Trigger the actual sending mechanism ---
        // This is where you would integrate with a real email service
        // like SendGrid, AWS SES, or an SMTP server.
        match new_notification.channel {
            NotificationChannel::Email => {
                // Simulate sending an email.
                println!(
                    "--- Sending Email ---\nTo: {}\nSubject: {}\nBody: {}\n---------------------",
                    new_notification.recipient, new_notification.subject, new_notification.message
                );
                // In a real app, you would:
                // 1. Call an email client library.
                // 2. If successful, update the `sent_at` timestamp in the database.
                // 3. Handle failures (e.g., retry logic, move to a dead-letter queue).
            }
            NotificationChannel::Sms => {
                // Simulate sending an SMS.
                println!(
                    "--- Sending SMS ---\nTo: {}\nMessage: {}\n-------------------",
                    new_notification.recipient, new_notification.message
                );
            }
            NotificationChannel::Push => {
                // Simulate sending a push notification.
                println!(
                    "--- Sending Push Notification ---\nTo Device Token: {}\nTitle: {}\nBody: {}\n-------------------------------",
                    new_notification.recipient, new_notification.subject, new_notification.message
                );
            }
        }

        Ok(created_notification)
    }

    /// Retrieves a single notification by its ID.
    pub async fn get_notification_by_id(&self, id: Uuid) -> Result<Option<Notification>, String> {
        self.notification_repository.get_by_id(id).await.map_err(|e| e.to_string())
    }

    pub async fn get_all_notifications(&self) -> Result<Vec<Notification>, String> {
        self.notification_repository.get_all().await.map_err(|e| format!("Database query failed: {:?}", e))
    }
}