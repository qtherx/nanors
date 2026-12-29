use crate::pg::schema::ToDoItemRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn get_all(pool: &PgPool) -> Result<Vec<ToDoItemRow>, NanoServiceError> {
    sqlx::query_as::<_, ToDoItemRow>("SELECT id, title, status FROM to_do_items")
        .fetch_all(pool)
        .await
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}
