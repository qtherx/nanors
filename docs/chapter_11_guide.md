# Chapter 11: Scoping Tasks to Authenticated Users (Middle-Ground Architecture)

This guide follows **Chapter 11** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our **single-binary `todo-server`** (no separate `auth-server` network hop) and our feature-based `Storage` (`json-file` & `postgres`).

**What we're doing and why:**
- In Chapter 10, we built `/v1/auth/register` and `/v1/auth/login` returning a JWT with `user_id: Uuid`.
- In Chapter 11, we **enforce** that JWT on `/v1/item/*` routes: `HeaderToken` decodes the JWT to extract `user_id`, `to_do_items` is scoped to `user_id`, and `todo-frontend` gets a Login/Register screen.

---

## 11.1 High-Level Concepts

| Component | Change in Chapter 11 | Why It Matters |
| :--- | :--- | :--- |
| **`todo-shared`** | `HeaderToken` decodes JWT (`Authorization: Bearer <token>`) into `user_id: Uuid` | Every protected handler gets the authenticated `user_id` automatically |
| **`migrations/`** | Adds `user_id UUID NOT NULL` to `to_do_items` | Isolates tasks per user in Postgres |
| **`todo-core-data` / `domain` / `api`** | `get_all`, `save_one`, `update_one`, `delete_one` filter by `user_id` | Users can only read/modify their own tasks |
| **`todo-frontend`** | Login/Register form + `localStorage` JWT + `Authorization` header | Full end-to-end authenticated UX |

---

## 11.2 Step 1: Decode JWT in `HeaderToken` (`todo-backend/shared`)

Add `jsonwebtoken.workspace = true` and `uuid.workspace = true` to `todo-backend/shared/Cargo.toml`.

Update `todo-backend/shared/src/extractors.rs`:
```rust
use actix_web::{FromRequest, HttpRequest, dev::Payload};
use futures_util::future::{Ready, err, ok};
use jsonwebtoken::{DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::{NanoServiceError, NanoServiceErrorStatus};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: Uuid,
    pub exp: usize,
}

pub struct HeaderToken {
    pub user_id: Uuid,
}

impl FromRequest for HeaderToken {
    type Error = NanoServiceError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let Some(raw) = req.headers().get("Authorization").and_then(|v| v.to_str().ok()) else {
            return err(NanoServiceError::new(
                "Missing Authorization header",
                NanoServiceErrorStatus::InvalidInput,
            ));
        };

        let token = raw.strip_prefix("Bearer ").unwrap_or(raw);
        let secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev_secret_change_me".to_string());

        match decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        ) {
            Ok(data) => ok(HeaderToken {
                user_id: data.claims.user_id,
            }),
            Err(_) => err(NanoServiceError::new(
                "Invalid or expired token",
                NanoServiceErrorStatus::InvalidInput,
            )),
        }
    }
}
```

---

## 11.3 Step 2: Migration — Add `user_id` to `to_do_items`

```bash
sqlx migrate add -r add_user_id_to_to_do_items
```

### `migrations/<timestamp>_add_user_id_to_to_do_items.up.sql`
```sql
TRUNCATE TABLE to_do_items;
ALTER TABLE to_do_items
    ADD COLUMN user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE;
```

### `migrations/<timestamp>_add_user_id_to_to_do_items.down.sql`
```sql
ALTER TABLE to_do_items DROP COLUMN IF EXISTS user_id;
```

---

## 11.4 Step 3: Scope `Storage`, `domain`, and `api` to `user_id`

1. **`todo-backend/core/data/src/storage.rs`:**
   - Add `user_id: Uuid` to `StoredItem` and pass `user_id: Uuid` to `get_all`, `save_one`, `update_one`, `delete_one`.
   - In `Postgres`: filter `WHERE user_id = $1` (and `INSERT ... (title, status, user_id)`).
   - In `JsonFile`: filter/store items per `user_id`.
2. **`todo-backend/core/domain/src/api.rs`:**
   - Pass `user_id: Uuid` into `get_all`, `get_by_name`, `create`, `update`, `delete`.
3. **`todo-backend/core/api/src/views.rs`:**
   - Add `token: HeaderToken` parameter to **all** handlers (`get_all_handler`, `get_by_name_handler`, `create_handler`, `update_handler`, `delete_handler`) and pass `token.user_id` to `todo-core-domain`.

---

## 11.5 Step 4: Frontend Auth UI (`todo-frontend`)

1. **`todo-frontend/src/api/authApi.ts`:** Add `login(email, password)` and `register(email, password)` calling `/v1/auth/login` and `/v1/auth/register`, storing `token` in `localStorage`.
2. **`todo-frontend/src/api/todoApi.ts`:** Attach `Authorization: Bearer ${localStorage.getItem("token")}` to all `/v1/item/*` requests.
3. **`todo-frontend/src/App.tsx`:** If no `token` is in state/`localStorage`, render a Login/Register form; otherwise render the To-Do list + a **Logout** button.

---

## Next Step
In **Chapter 12**, we add **Unit & Integration Tests** for `domain`, `data`, and `api`!
