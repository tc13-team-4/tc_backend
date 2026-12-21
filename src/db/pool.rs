use sqlx::{pool::PoolOptions, Postgres};
use std::time::Duration;

pub type DbPool = sqlx::Pool<Postgres>;

pub async fn create_pool(database_url: &str) -> Result<DbPool, sqlx::Error> {
    PoolOptions::<Postgres>::new()
        .max_connections(10)
        .min_connections(1)
        .max_lifetime(Some(Duration::from_secs(1800)))
        .idle_timeout(Some(Duration::from_secs(600)))
        .connect(database_url)
        .await
}
