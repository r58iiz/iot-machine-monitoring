use sqlx::{PgPool, migrate::MigrateError, postgres::PgPoolOptions};
use std::time::Duration;

pub type Db = PgPool;

pub async fn create_pool(database_url: &str) -> Result<Db, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(300))
        .max_lifetime(Duration::from_secs(1800))
        .connect(database_url)
        .await
}

pub async fn run_migrations(pool: &Db) -> Result<(), MigrateError> {
    sqlx::migrate!("./../../migrations").run(pool).await
}
