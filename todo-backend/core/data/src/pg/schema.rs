use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ToDoItemRow {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub user_id: Uuid,
}
