use serde::{Deserialize, Serialize};
use todo_shared::errors::NanoServiceError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredItem {
    pub title: String,
    pub status: String,
}

#[derive(Clone)]
pub enum Storage {
    #[cfg(feature = "postgres")]
    Postgres(sqlx::PgPool),
    #[cfg(feature = "json-file")]
    JsonFile(String),
}

impl Storage {
    pub async fn get_all(&self) -> Result<Vec<StoredItem>, NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            Storage::Postgres(pool) => {
                let rows = crate::pg::transactions::get::get_all(pool).await?;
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
                let raw = crate::jsonfile::get_all(path)?;
                Ok(raw
                    .into_iter()
                    .map(|(title, status)| StoredItem {
                        title,
                        status: status.as_str().unwrap_or("UNKNOWN").to_string(),
                    })
                    .collect())
            }
        }
    }

    pub async fn save_one(&self, title: String, status: String) -> Result<(), NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            Storage::Postgres(pool) => {
                crate::pg::transactions::create::save_one(pool, title, status).await?;
                Ok(())
            }
            #[cfg(feature = "json-file")]
            Storage::JsonFile(path) => {
                crate::jsonfile::save_item(path, &title, serde_json::json!(status))
            }
        }
    }

    pub async fn update_one(&self, title: String, status: String) -> Result<(), NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            Storage::Postgres(pool) => {
                crate::pg::transactions::update::update_one(pool, title, status).await?;
                Ok(())
            }
            #[cfg(feature = "json-file")]
            Storage::JsonFile(path) => {
                crate::jsonfile::save_item(path, &title, serde_json::json!(status))
            }
        }
    }

    pub async fn delete_one(&self, title: String) -> Result<(), NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            Storage::Postgres(pool) => {
                crate::pg::transactions::delete::delete_one(pool, title).await
            }
            #[cfg(feature = "json-file")]
            Storage::JsonFile(path) => crate::jsonfile::delete_item(path, &title),
        }
    }
}
