use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::models::accounts::AccountRole;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct UserResponse {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: AccountRole,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
