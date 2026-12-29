# Chapter 15: End-to-End Testing

This guide follows **Chapter 15** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our `nanors` workspace in [STRUCTURE.md](file:///home/samandar/Projects/p/nanors/docs/STRUCTURE.md) using Z2P's `lib.rs` + `spawn_app()` pattern.

**What we're doing and why:**
- Unit tests verify individual functions; **E2E tests** verify the full HTTP stack (routing, `HeaderToken` extraction, JSON serialization, `Storage`, and status codes).
- We extract `build_app(...)` into `todo-backend/server/src/lib.rs` so `todo-backend/server/tests/api_e2e.rs` can spawn the real Actix app on an ephemeral port (`127.0.0.1:0`) and hit it with `reqwest`.

---

## 15.1 Step 1: Add `reqwest` to `[dev-dependencies]`

In `todo-backend/server/Cargo.toml`:
```toml
[dev-dependencies]
reqwest = { version = "0.12", features = ["json"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
uuid.workspace = true
```

---

## 15.2 Step 2: Extract `todo-backend/server/src/lib.rs`

Move `App::new()` configuration into `pub fn run_server(...)` / `pub async fn spawn_app()` so both `main.rs` and `tests/` use the exact same router, middleware, and `AppState`.

---

## 15.3 Step 3: E2E Test (`todo-backend/server/tests/api_e2e.rs`)

```rust
#[tokio::test]
async fn register_login_and_crud_task_e2e() {
    let base_url = spawn_app().await;
    let client = reqwest::Client::new();

    // 1. Register user -> receive JWT
    let auth: serde_json::Value = client
        .post(format!("{base_url}/v1/auth/register"))
        .json(&serde_json::json!({ "email": "e2e@test.com", "password": "secret" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let token = auth["token"].as_str().unwrap();

    // 2. Create task with Authorization: Bearer <token>
    let res = client
        .post(format!("{base_url}/v1/item/create"))
        .bearer_auth(token)
        .json(&serde_json::json!({ "title": "E2E Task", "status": "PENDING" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 201);
}
```
