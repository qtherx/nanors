use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn delete_one(pool: &PgPool, title: String) -> Result<(), NanoServiceError> {
    sqlx::query("DELETE FROM to_do_items WHERE title = $1")
        .bind(title)
        .execute(pool)
        .await
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    Ok(())
}
