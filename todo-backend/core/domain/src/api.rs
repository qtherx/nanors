use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use todo_core_data::pg::transactions::{
    create::save_one, delete::delete_one, get::get_all as get_all_rows, update::update_one,
};
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

#[derive(Debug, Serialize, Deserialize)]
pub struct ToDoItemDto {
    pub title: String,
    pub status: String,
}

pub async fn get_all(pool: &PgPool) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    let rows = get_all_rows(pool).await?;
    Ok(rows
        .into_iter()
        .map(|row| ToDoItemDto {
            title: row.title,
            status: row.status,
        })
        .collect())
}

pub async fn get_by_name(pool: &PgPool, name: &str) -> Result<ToDoItemDto, NanoServiceError> {
    let items = get_all(pool).await?;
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

pub async fn create(pool: &PgPool, item: ToDoItemDto) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    save_one(pool, item.title, item.status).await?;
    get_all(pool).await
}

pub async fn update(pool: &PgPool, item: ToDoItemDto) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    update_one(pool, item.title, item.status).await?;
    get_all(pool).await
}

pub async fn delete(pool: &PgPool, name: &str) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    delete_one(pool, name.to_string()).await?;
    get_all(pool).await
}
