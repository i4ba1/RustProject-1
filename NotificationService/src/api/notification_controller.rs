use actix_web::{get, post, web, HttpResponse, Responder};
use uuid::Uuid;

use crate::{
    services::notification_service::NotificationService, models::notification::CreateNotification,
};

// POST /notifications
// Handles the creation of a new notification.
#[post("/notifications")]
async fn create_notification(
    service: web::Data<NotificationService>,
    new_notification: web::Json<CreateNotification>,
) -> impl Responder {
    log::info!("Received POST request to create notification");

    let new_notification = new_notification.into_inner();
    log::debug!("Parsed notification request: {:?}", new_notification);

    match service.create_notification(new_notification).await {
        Ok(notification) => {
            log::info!("Successfully created notification via API");
            HttpResponse::Created().json(notification)
        },
        Err(e) => {
            log::error!("Service layer error during notification creation: {}", e);
            HttpResponse::InternalServerError().body(format!("Service error: {}", e))
        }
    }
}

// GET /notifications
// Retrieves all notifications.
#[get("/notifications")]
async fn get_all_notifications(service: web::Data<NotificationService>) -> impl Responder {
    match service.get_all_notifications().await {
        Ok(notifications) => HttpResponse::Ok().json(notifications),
        Err(e) => {
            // -- THIS IS THE IMPORTANT CHANGE --
            // We now capture the error `e` and print it to the console.
            eprintln!("Error retrieving notifications: {:?}", e);
            HttpResponse::InternalServerError().json("Failed to retrieve notifications")
        }
    }
}

// GET /notifications/{id}
// Retrieves a single notification by its UUID.
#[get("/notifications/{id}")]
async fn get_notification_by_id(
    service: web::Data<NotificationService>,
    id: web::Path<Uuid>,
) -> impl Responder {
    match service.get_notification_by_id(id.into_inner()).await {
        Ok(Some(notification)) => HttpResponse::Ok().json(notification),
        Ok(None) => HttpResponse::NotFound().body("Notification not found"),
        Err(e) => HttpResponse::InternalServerError().body(e),
    }
}

/// Configures the routes for the notification controller.
/// This function is registered in `main.rs`.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(create_notification)
        .service(get_all_notifications)
        .service(get_notification_by_id);
}
