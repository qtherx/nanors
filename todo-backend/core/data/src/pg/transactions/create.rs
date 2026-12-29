use crate::pg::schema::ToDoItemRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn save_one(
    pool: &PgPool,
    title: String,
    status: String,
) -> Result<ToDoItemRow, NanoServiceError> {
    sqlx::query_as::<_, ToDoItemRow>(
        "INSERT INTO to_do_items (title, status) VALUES ($1, $2) RETURNING id, title, status",
    )
    .bind(title)
    .bind(status)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}
