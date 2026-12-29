use serde::{Deserialize, Serialize};
use todo_shared::errors::NanoServiceError;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredItem {
    pub title: String,
    pub status: String,
}

#[cfg(feature = "json-file")]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct JsonTask {
    id: Uuid,
    title: String,
    status: String,
    user_id: Uuid,
}

#[derive(Clone)]
pub enum Storage {
    #[cfg(feature = "postgres")]
    Postgres(sqlx::PgPool),
    #[cfg(feature = "json-file")]
    JsonFile(String),
}

impl Storage {
    pub async fn get_all(&self, user_id: Uuid) -> Result<Vec<StoredItem>, NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            Storage::Postgres(pool) => {
                let rows = crate::pg::transactions::get::get_all(pool, user_id).await?;
                Ok(rows
                    .into_iter()
                    .map(|r| StoredItem {
                        title: r.title,
                        status: r.status,
                    })
                    .collect())
            }
            #[cfg(feature = "json-file")]
            Storage::JsonFile(path) => {
                let tasks = load_tasks(path)?;
                Ok(tasks
                    .into_iter()
                    .filter(|t| t.user_id == user_id)
                    .map(|t| StoredItem {
                        title: t.title,
                        status: t.status,
                    })
                    .collect())
            }
        }
    }

    pub async fn save_one(
        &self,
        user_id: Uuid,
        title: String,
        status: String,
    ) -> Result<(), NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            Storage::Postgres(pool) => {
                crate::pg::transactions::create::save_one(pool, user_id, title, status).await?;
                Ok(())
            }
            #[cfg(feature = "json-file")]
            Storage::JsonFile(path) => {
                let mut tasks = load_tasks(path)?;
                tasks.push(JsonTask {
                    id: Uuid::now_v7(),
                    title,
                    status,
                    user_id,
                });
                save_tasks(path, &tasks)
            }
        }
    }

    pub async fn update_one(
        &self,
        user_id: Uuid,
        title: String,
        status: String,
    ) -> Result<(), NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            Storage::Postgres(pool) => {
                crate::pg::transactions::update::update_one(pool, user_id, title, status).await?;
                Ok(())
            }
            #[cfg(feature = "json-file")]
            Storage::JsonFile(path) => {
                let mut tasks = load_tasks(path)?;
                let task = tasks
                    .iter_mut()
                    .find(|t| t.user_id == user_id && t.title == title)
                    .ok_or_else(|| {
                        NanoServiceError::new(
                            format!("Task '{title}' not found"),
                            todo_shared::errors::NanoServiceErrorStatus::NotFound,
                        )
                    })?;
                task.status = status;
                save_tasks(path, &tasks)
            }
        }
    }

    pub async fn delete_one(&self, user_id: Uuid, title: String) -> Result<(), NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            Storage::Postgres(pool) => {
                crate::pg::transactions::delete::delete_one(pool, user_id, title).await
            }
            #[cfg(feature = "json-file")]
            Storage::JsonFile(path) => {
                let mut tasks = load_tasks(path)?;
                tasks.retain(|t| !(t.user_id == user_id && t.title == title));
                save_tasks(path, &tasks)
            }
        }
    }
}

#[cfg(feature = "json-file")]
fn load_tasks(path: &str) -> Result<Vec<JsonTask>, NanoServiceError> {
    use std::fs::OpenOptions;
    use std::io::Read;
    use todo_shared::errors::NanoServiceErrorStatus;

    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

    if contents.trim().is_empty() {
        return Ok(Vec::new());
    }

    serde_json::from_str(&contents)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}

#[cfg(feature = "json-file")]
fn save_tasks(path: &str, tasks: &[JsonTask]) -> Result<(), NanoServiceError> {
    use std::fs::File;
    use todo_shared::errors::NanoServiceErrorStatus;

    let file = File::create(path)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    serde_json::to_writer_pretty(file, tasks)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}
