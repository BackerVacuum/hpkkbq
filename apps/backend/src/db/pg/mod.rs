// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use anyhow::Context;
use sqlx::postgres::{PgPool, PgPoolOptions};

/// Create a PostgreSQL connection pool and run migrations
pub async fn create_pool(database_url: &str) -> anyhow::Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await
        .context("Failed to connect to PostgreSQL")?;

    // Run migrations automatically
    log::info!("Running PostgreSQL migrations...");
    sqlx::migrate!("./src/db/pg/migrations")
        .run(&pool)
        .await
        .context("Failed to run PostgreSQL migrations")?;
    log::info!("✅ PostgreSQL migrations complete");

    Ok(pool)
}
