use crate::pg::schema::ToDoItemRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};
use uuid::Uuid;

pub async fn update_one(
    pool: &PgPool,
    user_id: Uuid,
    title: String,
    status: String,
) -> Result<ToDoItemRow, NanoServiceError> {
    sqlx::query_as::<_, ToDoItemRow>(
        "UPDATE to_do_items SET status = $1 WHERE title = $2 AND user_id = $3 RETURNING id, title, status, user_id",
    )
    .bind(status)
    .bind(title)
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::NotFound))
}
