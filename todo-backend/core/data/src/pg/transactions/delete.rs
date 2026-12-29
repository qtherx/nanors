use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};
use uuid::Uuid;

pub async fn delete_one(
    pool: &PgPool,
    user_id: Uuid,
    title: String,
) -> Result<(), NanoServiceError> {
    sqlx::query("DELETE FROM to_do_items WHERE title = $1 AND user_id = $2")
        .bind(title)
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    Ok(())
}
