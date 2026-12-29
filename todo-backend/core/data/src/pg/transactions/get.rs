use crate::pg::schema::ToDoItemRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};
use uuid::Uuid;

pub async fn get_all(pool: &PgPool, user_id: Uuid) -> Result<Vec<ToDoItemRow>, NanoServiceError> {
    sqlx::query_as::<_, ToDoItemRow>(
        "SELECT id, title, status, user_id FROM to_do_items WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}
