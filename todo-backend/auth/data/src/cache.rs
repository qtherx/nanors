use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    pub user_id: Uuid,
}

#[derive(Clone)]
pub struct SessionCache {
    client: redis::Client,
}

impl SessionCache {
    pub fn new(redis_url: &str) -> Result<Self, NanoServiceError> {
        let client = redis::Client::open(redis_url)
            .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
        Ok(Self { client })
    }

    pub async fn set_session(
        &self,
        user_id: Uuid,
        ttl_seconds: u64,
    ) -> Result<(), NanoServiceError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

        let session = UserSession { user_id };
        let payload = serde_json::to_string(&session)
            .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

        let _: () = conn
            .set_ex(format!("session:{user_id}"), payload, ttl_seconds)
            .await
            .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
        Ok(())
    }

    pub async fn get_session(
        &self,
        user_id: Uuid,
    ) -> Result<Option<UserSession>, NanoServiceError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

        let raw: Option<String> = conn
            .get(format!("session:{user_id}"))
            .await
            .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

        raw.map(|s| {
            serde_json::from_str(&s)
                .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
        })
        .transpose()
    }

    pub async fn delete_session(&self, user_id: Uuid) -> Result<(), NanoServiceError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

        let _: () = conn
            .del(format!("session:{user_id}"))
            .await
            .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
        Ok(())
    }
}
