mod api;
mod models;
mod repositories;
mod services;

use crate::{
    api::notification_controller,
    repositories::{database, notification_repository::NotificationRepository},
    services::notification_service::NotificationService,
};
use actix_web::{App, HttpServer, middleware::Logger, web};
use std::sync::Arc;

use actix_web::dev::{ServiceRequest, ServiceResponse, Transform, Service};
use actix_web::{Error, HttpMessage};
use std::future::{Ready, ready};
use std::task::{Context, Poll};

pub struct RequestLogging;

impl<S, B> Transform<S, ServiceRequest> for RequestLogging
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = RequestLoggingMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RequestLoggingMiddleware { service }))
    }
}

pub struct RequestLoggingMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for RequestLoggingMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = S::Future;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        log::debug!("Incoming request: {} {}", req.method(), req.path());
        log::debug!("Request headers: {:?}", req.headers());
        self.service.call(req)
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("debug"));

    let pool = database::establish_connection()
        .await
        .expect("Failed to establish connection.");
    log::info!("Database connection pool established.");

    // Create instances of our repository and service.
    // Arc is used for thread-safe sharing of our service state.
    let notification_repo = Arc::new(NotificationRepository::new(pool.clone()));
    let notification_service = Arc::new(NotificationService::new(notification_repo));
    log::info!("Server starting up at http://127.0.0.1:8088");

    HttpServer::new(move || {
        App::new()
            // Share the notification service with all handlers.
            .app_data(web::Data::<NotificationService>::new(notification_service.as_ref().clone()))
            .wrap(RequestLogging)
            // Add a logger for requests.
            .wrap(Logger::default())
            // Configure the routes from our controller.
            .configure(notification_controller::config)
    })
    .bind("127.0.0.1:8088")?
    .run()
    .await
}
