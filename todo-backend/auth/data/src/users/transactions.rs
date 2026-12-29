use crate::users::schema::UserRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn create_user(
    pool: &PgPool,
    email: String,
    password_hash: String,
) -> Result<UserRow, NanoServiceError> {
    sqlx::query_as::<_, UserRow>(
        "INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING id, email, password_hash",
    )
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::InvalidInput))
}

pub async fn get_by_email(pool: &PgPool, email: &str) -> Result<UserRow, NanoServiceError> {
    sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::NotFound))
}
