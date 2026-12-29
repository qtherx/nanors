# Chapter 12: Caching Auth Sessions with Redis

This guide follows **Chapter 12** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our `nanors` workspace in [STRUCTURE.md](file:///home/samandar/Projects/p/nanors/docs/STRUCTURE.md).

**What we're doing and why:**
- JWTs are stateless—if a user logs out or you need to revoke a session immediately, a pure JWT stays valid until `exp`.
- In Chapter 12, we add **Redis** to cache active `UserSession`s with a TTL, check session validity on protected routes, and delete/invalidate sessions on `/v1/auth/logout`.

> **Where we diverge from the book & why:**
> The book builds a custom Rust **Redis C-module** (`redis-module`, `libcache_module.so`) loaded into a custom Redis Docker image. In production Rust, you almost never need a custom Redis C-module for session caching—standard **`redis:7-alpine`** + the **`redis` crate** (`SETEX`, `GET`, `DEL`) gives you the exact same session caching, TTL, and revocation with zero custom `.so` build complexity.

---

## 12.1 High-Level Concepts

| Component | Role in Chapter 12 | Why It Matters |
| :--- | :--- | :--- |
| **Redis (`docker-compose.yml`)** | In-memory key-value store on port `6379` | Sub-millisecond session lookups & automatic TTL expiration |
| **`UserSession`** | `{ user_id: Uuid, role: String }` serialized as JSON in Redis | Stores session state + enables instant revocation |
| **`SessionCache` (`AppState`)** | Wraps `redis::Client` (optional when Redis isn't running) | Clean `web::Data<SessionCache>` injection—no global `static` |
| **Login / Logout / Verify** | `login` writes session (`SETEX`), `logout` deletes it (`DEL`), `HeaderToken` / middleware checks it | True stateful session revocation on top of JWT |

---

## 12.2 Step 1: Add Redis to `docker-compose.yml` & `.env`

Add `redis` to `docker-compose.yml`:
```yaml
  redis:
    image: redis:7-alpine
    container_name: nanors_redis
    restart: always
    ports:
      - "6379:6379"
```

Add `REDIS_URL` to `.env` and `.env.example`:
```env
REDIS_URL=redis://127.0.0.1:6379/
```

---

## 12.3 Step 2: `Cargo.toml` & Dependencies

### Root `Cargo.toml`
```toml
redis = { version = "0.29", features = ["tokio-comp"] }
```

### `todo-backend/auth/data/Cargo.toml` & `todo-backend/server/Cargo.toml`
Add `redis.workspace = true` to `todo-backend/auth/data/Cargo.toml` and `todo-backend/server/Cargo.toml`.

---

## 12.4 Step 3: `UserSession` & `SessionCache` (`todo-backend/auth/data/src/cache.rs`)

```rust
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

    pub async fn get_session(&self, user_id: Uuid) -> Result<Option<UserSession>, NanoServiceError> {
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
```

---

## 12.5 Step 4: Wiring `SessionCache` into `auth` & `server`

1. **`todo-backend/server/src/main.rs`:** Initialize `SessionCache::new(&redis_url)` and register `.app_data(web::Data::new(session_cache))`.
2. **`todo-backend/auth/api/src/views.rs`:**
   - `login_handler` / `register_handler`: call `cache.set_session(user_id, 86400).await?`.
   - `logout_handler`: extract `HeaderToken` + `web::Data<SessionCache>` and call `cache.delete_session(token.user_id).await?`.
3. **Protected routes (`todo-backend/core/api/src/views.rs`):** Check `cache.get_session(token.user_id).await?`—if `None`, return `401 Unauthorized` (session expired or logged out).

---

## Next Step
In **Chapter 13+**, we cover **Unit & Integration Testing**, **Observability**, and **Deployment**!
