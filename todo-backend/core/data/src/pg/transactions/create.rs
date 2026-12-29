use crate::pg::schema::ToDoItemRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};
use uuid::Uuid;

pub async fn save_one(
    pool: &PgPool,
    user_id: Uuid,
    title: String,
    status: String,
) -> Result<ToDoItemRow, NanoServiceError> {
    sqlx::query_as::<_, ToDoItemRow>(
        "INSERT INTO to_do_items (title, status, user_id) VALUES ($1, $2, $3) RETURNING id, title, status, user_id",
    )
    .bind(title)
    .bind(status)
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}
