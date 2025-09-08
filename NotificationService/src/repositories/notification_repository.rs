use sqlx::PgPool;
use uuid::Uuid;

use crate::models::notification::{CreateNotification, Notification, NotificationChannel};

#[derive(Clone)]
pub struct NotificationRepository {
    pool: PgPool,
}

impl NotificationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Inserts a new notification into the database.
    pub async fn create(&self, new_notifications: &CreateNotification) -> Result<Notification, sqlx::Error> {
        let notification = sqlx::query_as!(
            Notification,
            // The `RETURNING *` clause returns the newly created row.
            r#"
            INSERT INTO notifications (recipient, subject, message, channel)
            VALUES ($1, $2, $3, $4)
            RETURNING id, recipient, subject, message, channel AS "channel: NotificationChannel", created_at, sent_at
            "#,
            new_notifications.recipient,
            new_notifications.subject,
            new_notifications.message,
            new_notifications.channel.to_string()
        )
            .fetch_one(&self.pool)
            .await?;

        Ok(notification)
    }

    /// Retrieves a notification by its ID.
    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Notification>, sqlx::Error> {
        let notification = sqlx::query_as!(
            Notification,
            r#"
            SELECT id, recipient, subject, message, channel AS "channel: _", created_at, sent_at
            FROM notifications
            WHERE id = $1
            "#,
            id
        )
            .fetch_optional(&self.pool)
            .await?;

        Ok(notification)
    }

    /// Retrieves all notifications.
    pub async fn get_all(&self) -> Result<Vec<Notification>, sqlx::Error> {
        let notifications = sqlx::query_as!(
            Notification,
            r#"
            SELECT id, recipient, subject, message, channel as "channel: NotificationChannel", created_at, sent_at
            FROM notifications
            ORDER BY created_at DESC
            "#
        )
            .fetch_all(&self.pool)
            .await?;

        Ok(notifications)
    }
}