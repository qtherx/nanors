# Chapter 9: Data Persistence with PostgreSQL

This guide follows **Chapter 9** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our workspace layout in [STRUCTURE.md](file:///home/samandar/Projects/p/nanors/docs/STRUCTURE.md) and upgraded with **Zero to Production in Rust** (`mailsleter`) patterns:
- **PostgreSQL 18** on port **5442** with native **`uuidv7()`** primary keys
- **`config.toml` / `config.example.toml`** + **`.env` / `.env.example`**
- **`web::Data<PgPool>`** in Actix `AppState` (no global `static` pool)
- **`migrations/`** with `sqlx-cli` (`.up.sql` / `.down.sql`) + `sqlx::migrate!()`

---

## 9.1 High-Level Concepts

| Concept | Role in Chapter 9 | Why It Matters |
| :--- | :--- | :--- |
| **Docker Compose (Postgres 18)** | Runs PostgreSQL 18 on port `5442` | Reproducible DB setup; native `uuidv7()` support |
| **`config.toml` + `.env`** | Separates app config from secrets (`DATABASE_URL`) | Clean 12-factor configuration |
| **`web::Data<PgPool>`** | Shared async connection pool in Actix `AppState` | No global state; testable and clean shutdown |
| **`sqlx-cli` Migrations** | Versioned `.up.sql` / `.down.sql` files in `migrations/` | Safe, repeatable schema evolution |

---

## 9.2 Step 1: PostgreSQL 18 with Docker & Config Files

### `docker-compose.yml`
```yaml
services:
  postgres:
    image: postgres:18-alpine
    container_name: nanors_postgres
    restart: always
    environment:
      POSTGRES_USER: username
      POSTGRES_PASSWORD: password
      POSTGRES_DB: to_do
    ports:
      - "5442:5432"
    volumes:
      - postgres_data:/var/lib/postgresql

volumes:
  postgres_data:
```

> **Postgres 18+ Note:** In `postgres:18-alpine` and newer, mount the volume at `/var/lib/postgresql` (not `/var/lib/postgresql/data`), because Postgres 18+ stores data in a major-version subdirectory for `pg_upgrade` compatibility.

Start/stop it in the background:
```bash
docker compose up -d
# Stop later with: docker compose down
```

### `.env.example` & `.env`
```env
DATABASE_URL=postgres://username:password@localhost:5442/to_do
```

### `config.example.toml` & `config.toml`
```toml
[application]
host = "127.0.0.1"
port = 8080

[database]
host = "localhost"
port = 5442
username = "username"
password = "password"
database_name = "to_do"
```

---

## 9.3 Step 2: `Cargo.toml` & Dependencies

### Root `Cargo.toml`
```toml
[workspace.dependencies]
actix-web = "4"
config = "0.15"
dotenvy = "0.15"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "macros", "migrate", "uuid"] }
thiserror = "2"
uuid = { version = "1", features = ["serde", "v7"] }
```

### `todo-backend/core/data/Cargo.toml`
```toml
[package]
name = "todo-core-data"
version = "0.1.0"
edition = "2024"

[features]
default = ["sqlx-postgres"]
json-file = []
sqlx-postgres = ["dep:sqlx"]

[dependencies]
serde.workspace = true
serde_json.workspace = true
sqlx = { workspace = true, optional = true }
todo-shared = { path = "../../shared" }
uuid.workspace = true
```

### `todo-backend/core/domain/Cargo.toml`
```toml
[dependencies]
serde.workspace = true
serde_json.workspace = true
sqlx.workspace = true
todo-core-data = { path = "../data" }
todo-shared = { path = "../../shared" }
uuid.workspace = true
```

### `todo-backend/core/api/Cargo.toml`
```toml
[dependencies]
actix-web.workspace = true
sqlx.workspace = true
todo-core-domain = { path = "../domain" }
todo-shared = { path = "../../shared" }
```

### `todo-backend/server/Cargo.toml`
```toml
[dependencies]
actix-web.workspace = true
config.workspace = true
dotenvy.workspace = true
serde.workspace = true
serde_json.workspace = true
sqlx.workspace = true
todo-core-api = { path = "../core/api" }
todo-core-data = { path = "../core/data" }
todo-core-domain = { path = "../core/domain" }
```

---

## 9.4 Step 3: Migrations (`migrations/` + `sqlx-cli`)

Create the migration files:
```bash
sqlx migrate add -r create_to_do_items_table
```

### `migrations/<timestamp>_create_to_do_items_table.up.sql`
```sql
CREATE TABLE IF NOT EXISTS to_do_items (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    title VARCHAR NOT NULL UNIQUE,
    status VARCHAR NOT NULL
);
```

### `migrations/<timestamp>_create_to_do_items_table.down.sql`
```sql
DROP TABLE IF EXISTS to_do_items;
```

Run migrations via CLI or automatically on server startup with `sqlx::migrate!("../../migrations").run(&pool).await`.

---

## 9.5 Step 4: Database Transactions (`todo-backend/core/data`)

### `src/to_do_items/schema.rs`
```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ToDoItemRow {
    pub id: Uuid,
    pub title: String,
    pub status: String,
}
```

### `src/to_do_items/transactions/get.rs`
```rust
use crate::to_do_items::schema::ToDoItemRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn get_all(pool: &PgPool) -> Result<Vec<ToDoItemRow>, NanoServiceError> {
    sqlx::query_as::<_, ToDoItemRow>("SELECT id, title, status FROM to_do_items")
        .fetch_all(pool)
        .await
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}
```

### `src/to_do_items/transactions/create.rs`
```rust
use crate::to_do_items::schema::ToDoItemRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn save_one(
    pool: &PgPool,
    title: String,
    status: String,
) -> Result<ToDoItemRow, NanoServiceError> {
    sqlx::query_as::<_, ToDoItemRow>(
        "INSERT INTO to_do_items (title, status) VALUES ($1, $2) RETURNING id, title, status",
    )
    .bind(title)
    .bind(status)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}
```

### `src/to_do_items/transactions/update.rs`
```rust
use crate::to_do_items::schema::ToDoItemRow;
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn update_one(
    pool: &PgPool,
    title: String,
    status: String,
) -> Result<ToDoItemRow, NanoServiceError> {
    sqlx::query_as::<_, ToDoItemRow>(
        "UPDATE to_do_items SET status = $1 WHERE title = $2 RETURNING id, title, status",
    )
    .bind(status)
    .bind(title)
    .fetch_one(pool)
    .await
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::NotFound))
}
```

### `src/to_do_items/transactions/delete.rs`
```rust
use sqlx::PgPool;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub async fn delete_one(pool: &PgPool, title: String) -> Result<(), NanoServiceError> {
    sqlx::query("DELETE FROM to_do_items WHERE title = $1")
        .bind(title)
        .execute(pool)
        .await
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    Ok(())
}
```

---

## 9.6 Step 5: Wiring `AppState` (`web::Data<PgPool>`) in `api` & `server`

1. **`todo-backend/core/api/src/views.rs`:** Extract `pool: web::Data<PgPool>` in handlers and pass `pool.get_ref()` to `todo-core-domain`.
2. **`todo-backend/server/src/main.rs`:** Load `config.toml` + `.env`, build `PgPoolOptions::new().connect(&database_url).await`, run `sqlx::migrate!("../../migrations").run(&pool).await`, and register `.app_data(web::Data::new(pool.clone()))` on `App::new()`.

---

## Next Step
In **Chapter 10**, we add **User Sessions & Auth** (`todo-backend/auth/{domain,data,api}`) so tasks belong to authenticated users.
