use sqlx::{Connection, postgres::PgConnection};

pub async fn connect(database_url: &str) -> Result<PgConnection, sqlx::Error> {
    PgConnection::connect(database_url).await
}
