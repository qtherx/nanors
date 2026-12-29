use serde::{Deserialize, Serialize};
use todo_core_data::storage::Storage;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ToDoItemDto {
    pub title: String,
    pub status: String,
}

pub async fn get_all(storage: &Storage) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    let items = storage.get_all().await?;
    Ok(items
        .into_iter()
        .map(|item| ToDoItemDto {
            title: item.title,
            status: item.status,
        })
        .collect())
}

pub async fn get_by_name(storage: &Storage, name: &str) -> Result<ToDoItemDto, NanoServiceError> {
    let items = get_all(storage).await?;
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
    item: ToDoItemDto,
) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    storage.save_one(item.title, item.status).await?;
    get_all(storage).await
}

pub async fn update(
    storage: &Storage,
    item: ToDoItemDto,
) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    storage.update_one(item.title, item.status).await?;
    get_all(storage).await
}

pub async fn delete(storage: &Storage, name: &str) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    storage.delete_one(name.to_string()).await?;
    get_all(storage).await
}
