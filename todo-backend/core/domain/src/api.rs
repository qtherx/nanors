use serde::{Deserialize, Serialize};
use todo_core_data::storage::Storage;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ToDoItemDto {
    pub title: String,
    pub status: String,
}

pub async fn get_all(storage: &Storage, user_id: Uuid) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    let items = storage.get_all(user_id).await?;
    Ok(items
        .into_iter()
        .map(|item| ToDoItemDto {
            title: item.title,
            status: item.status,
        })
        .collect())
}

pub async fn get_by_name(
    storage: &Storage,
    user_id: Uuid,
    name: &str,
) -> Result<ToDoItemDto, NanoServiceError> {
    let items = get_all(storage, user_id).await?;
    items
        .into_iter()
        .find(|item| item.title == name)
        .ok_or_else(|| {
            NanoServiceError::new(
                format!("Task '{name}' not found"),
                NanoServiceErrorStatus::NotFound,
            )
        })
}

pub async fn create(
    storage: &Storage,
    user_id: Uuid,
    item: ToDoItemDto,
) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    storage.save_one(user_id, item.title, item.status).await?;
    get_all(storage, user_id).await
}

pub async fn update(
    storage: &Storage,
    user_id: Uuid,
    item: ToDoItemDto,
) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    storage.update_one(user_id, item.title, item.status).await?;
    get_all(storage, user_id).await
}

pub async fn delete(
    storage: &Storage,
    user_id: Uuid,
    name: &str,
) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    storage.delete_one(user_id, name.to_string()).await?;
    get_all(storage, user_id).await
}
