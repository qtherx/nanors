use crate::pg::schema::ToDoItemRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn update_one(
    pool: &PgPool,
    title: String,
    status: String,
) -> Result<ToDoItemRow, NanoServiceError> {
    sqlx::query_as::<_, ToDoItemRow>(
        "UPDATE to_do_items SET status = $1 WHERE title = $2 RETURNING id, title, status",
    )
    .bind(status)
    .bind(title)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::NotFound))
}
