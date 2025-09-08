use sqlx::{postgres::PgPoolOptions, PgPool, Pool, Postgres};
use std::env;

pub type dbPool = Pool<Postgres>;

pub async fn create_pool() -> dbPool {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("Failed to create database pool")
}

pub async fn establish_connection() -> Result<PgPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    PgPoolOptions::new()
        .max_connections(5) // You can configure the pool size.
        .connect(&database_url)
        .await
}