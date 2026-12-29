# Chapter 10: Managing User Sessions

This guide follows **Chapter 10** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our workspace layout in [STRUCTURE.md](file:///home/samandar/Projects/p/nanors/docs/STRUCTURE.md) and our **Z2P + `AppState`** patterns.

**What we're doing and why:**

- Right now, all tasks in `to_do_items` are global—anyone can see or edit anyone else's tasks.
- In Chapter 10, we add an **`auth` nanoservice** (`todo-backend/auth/{data,domain,api}`) with user registration, password hashing (`argon2`), and login issuing a **JWT** containing `user_id: Uuid`.
- We then update `HeaderToken` in `todo-shared` to decode/verify that JWT and scope `to_do_items` to the authenticated `user_id`.

---

## 10.1 High-Level Concepts

| Component              | Location                    | Responsibility                                                                      |
| :--------------------- | :-------------------------- | :---------------------------------------------------------------------------------- |
| **`todo-auth-data`**   | `todo-backend/auth/data/`   | `users` table schema (`UserRow`) & `sqlx` queries (`create_user`, `get_by_email`)   |
| **`todo-auth-domain`** | `todo-backend/auth/domain/` | Password hashing/verification (`argon2`), JWT encode/decode, `register` & `login`   |
| **`todo-auth-api`**    | `todo-backend/auth/api/`    | Actix routes (`/v1/auth/register`, `/v1/auth/login`, `/v1/auth/logout`)             |
| **`todo-shared`**      | `todo-backend/shared/`      | `HeaderToken` extractor updated to decode & verify JWT (`user_id: Uuid`)            |
| **`migrations/`**      | Root `migrations/`          | `users` table (`id UUID PRIMARY KEY DEFAULT uuidv7()`) + `user_id` on `to_do_items` |

---

## 10.2 Step 1: `Cargo.toml` & Dependencies

### Root `Cargo.toml`

Add `"todo-backend/auth/*"` to `members` and add `argon2`, `jsonwebtoken`, and `time` to `[workspace.dependencies]`:

```toml
[workspace]
resolver = "3"
members = [
    "todo-backend/auth/*",
    "todo-backend/core/*",
    "todo-backend/server",
    "todo-backend/shared",
]

[workspace.dependencies]
argon2 = "0.5"
jsonwebtoken = "9"
time = "0.3"
utoipa = { version = "5", features = ["actix_extras", "uuid"] }
utoipa-swagger-ui = { version = "9", features = ["actix-web"] }
```

### `todo-backend/auth/data/Cargo.toml`

```toml
[package]
name = "todo-auth-data"
version = "0.1.0"
edition = "2024"

[dependencies]
serde.workspace = true
sqlx.workspace = true
todo-shared = { path = "../../shared" }
uuid.workspace = true
```

### `todo-backend/auth/domain/Cargo.toml`

```toml
[package]
name = "todo-auth-domain"
version = "0.1.0"
edition = "2024"

[dependencies]
argon2.workspace = true
jsonwebtoken.workspace = true
serde.workspace = true
sqlx.workspace = true
time.workspace = true
todo-auth-data = { path = "../data" }
todo-shared = { path = "../../shared" }
uuid.workspace = true
```

### `todo-backend/auth/api/Cargo.toml`

```toml
[package]
name = "todo-auth-api"
version = "0.1.0"
edition = "2024"

[dependencies]
actix-web.workspace = true
sqlx.workspace = true
todo-auth-domain = { path = "../domain" }
todo-shared = { path = "../../shared" }
```

### `todo-backend/server/Cargo.toml`

Add `todo-auth-api = { path = "../auth/api", default-features = false }`, `utoipa.workspace = true`, and `utoipa-swagger-ui.workspace = true`, and wire `todo-auth-api/json-file` + `todo-auth-api/postgres` into `json-file` and `postgres` features.

---

---

## 10.3 Step 2: Database Migrations (`users` Table)

```bash
sqlx migrate add -r create_users_table
```

### `migrations/<timestamp>_create_users_table.up.sql`

```sql
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    email VARCHAR NOT NULL UNIQUE,
    password_hash VARCHAR NOT NULL
);
```

### `migrations/<timestamp>_create_users_table.down.sql`

```sql
DROP TABLE IF EXISTS users;
```

---

## 10.4 Step 3: Auth Data Layer (`todo-backend/auth/data`)

**Why:** Isolates `users` SQL queries from password hashing and HTTP logic.

### `src/users/schema.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
}
```

### `src/users/transactions.rs`

```rust
use crate::users::schema::UserRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn create_user(
    pool: &PgPool,
    email: String,
    password_hash: String,
) -> Result<UserRow, NanoServiceError> {
    sqlx::query_as::<_, UserRow>(
        "INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING id, email, password_hash",
    )
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::InvalidInput))
}

pub async fn get_by_email(pool: &PgPool, email: &str) -> Result<UserRow, NanoServiceError> {
    sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::NotFound))
}
```

---

## 10.5 Step 4: Auth Domain Layer (`todo-backend/auth/domain`)

**Why:** Handles password hashing (`argon2`), password verification, and JWT creation/decoding—never storing plaintext passwords.

### `src/password.rs`

```rust
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub fn hash_password(password: &str) -> Result<String, NanoServiceError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, NanoServiceError> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}
```

### `src/jwt.rs`

```rust
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: Uuid,
    pub exp: usize,
}

fn secret() -> String {
    std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev_secret_change_me".to_string())
}

pub fn encode_jwt(user_id: Uuid) -> Result<String, NanoServiceError> {
    let exp = (OffsetDateTime::now_utc() + Duration::hours(24)).unix_timestamp() as usize;
    let claims = Claims { user_id, exp };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret().as_bytes()),
    )
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}

pub fn decode_jwt(token: &str) -> Result<Claims, NanoServiceError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret().as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::InvalidInput))
}
```

### `src/api.rs` (`register` & `login`)

```rust
use crate::{
    jwt::encode_jwt,
    password::{hash_password, verify_password},
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use todo_auth_data::users::transactions::{create_user, get_by_email};
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

#[derive(Debug, Deserialize)]
pub struct AuthRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
}

pub async fn register(pool: &PgPool, req: AuthRequest) -> Result<AuthResponse, NanoServiceError> {
    let hash = hash_password(&req.password)?;
    let user = create_user(pool, req.email, hash).await?;
    let token = encode_jwt(user.id)?;
    Ok(AuthResponse { token })
}

pub async fn login(pool: &PgPool, req: AuthRequest) -> Result<AuthResponse, NanoServiceError> {
    let user = get_by_email(pool, &req.email).await?;
    if !verify_password(&req.password, &user.password_hash)? {
        return Err(NanoServiceError::new(
            "Invalid credentials",
            NanoServiceErrorStatus::InvalidInput,
        ));
    }
    let token = encode_jwt(user.id)?;
    Ok(AuthResponse { token })
}
```

---

## 10.6 Step 5: Auth API (`todo-backend/auth/api`) & Server Wiring

### `todo-backend/auth/api/src/views.rs`

```rust
use actix_web::{HttpResponse, web};
use sqlx::PgPool;
use todo_auth_domain::api::{AuthRequest, login, register};
use todo_shared::errors::NanoServiceError;

pub async fn register_handler(
    pool: web::Data<PgPool>,
    body: web::Json<AuthRequest>,
) -> Result<HttpResponse, NanoServiceError> {
    let res = register(pool.get_ref(), body.into_inner()).await?;
    Ok(HttpResponse::Created().json(res))
}

pub async fn login_handler(
    pool: web::Data<PgPool>,
    body: web::Json<AuthRequest>,
) -> Result<HttpResponse, NanoServiceError> {
    let res = login(pool.get_ref(), body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(res))
}

pub async fn logout_handler() -> HttpResponse {
    HttpResponse::Ok().body("Logged out")
}

pub fn auth_views_factory(app: &mut web::ServiceConfig) {
    app.service(
        web::scope("/v1/auth")
            .route("/register", web::post().to(register_handler))
            .route("/login", web::post().to(login_handler))
            .route("/logout", web::post().to(logout_handler)),
    );
}
```

In `todo-backend/server/src/main.rs`, mount `.configure(auth_views_factory)` alongside `.configure(views_factory)`.

## 10.7 Step 6: Feature-Based `AuthStorage` & `utoipa` Swagger (`/docs`)

1. **`AuthStorage` (`todo-auth-data`):** Mirror `Storage` from `todo-core-data` with `AuthStorage::Postgres(PgPool)` (`postgres` feature) and `AuthStorage::JsonFile(String)` (`json-file` feature, persisting to `target/users.json`), and extract `web::Data<AuthStorage>` in `todo-auth-api`.
2. **`utoipa` Swagger UI (`/docs`):** Define `#[derive(OpenApi)] struct ApiDoc;` in `todo-server` and mount `SwaggerUi::new("/docs/{_:.*}").url("/api-docs/openapi.json", ApiDoc::openapi())` **before** the SPA fallback `/{filename:.*}` so `http://127.0.0.1:8080/docs/` serves Swagger UI instead of `index.html`.

---

## Next Step

In **Chapter 11**, we connect the **React frontend** to `/v1/auth/login` and `/v1/auth/register` and store the JWT in browser storage.
