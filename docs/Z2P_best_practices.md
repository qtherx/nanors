# Zero to Production in Rust — Best Practices Audit (`nanors`)

This document tracks which *Zero to Production in Rust* (Z2P) best practices we have already adopted in `nanors` and which ones remain for **Chapter 15.1** before AWS/LocalStack deployment.

---

## Already Adopted

- **No global `static` state:** `Storage`, `AuthStorage`, and `SessionCache` are injected via Actix `AppState` (`web::Data<...>`).
- **Typed errors (`thiserror`):** `NanoServiceError` in `todo-shared` implements `std::error::Error` and `actix_web::ResponseError`.
- **12-factor configuration:** `config.toml` / `config.example.toml` + `.env` / `.env.example` loaded via `config` + `dotenvy`.
- **Versioned migrations:** `migrations/` managed with `sqlx-cli` (`.up.sql` / `.down.sql`) and Postgres 18 `uuidv7()` primary keys.
- **Structured observability:** `tracing` + `tracing-subscriber` + `tracing-actix-web` in `todo-backend/server/src/telemetry.rs`.
- **Testable server architecture:** `build_server` extracted into `todo-backend/server/src/lib.rs` with `spawn_app()` + `reqwest` E2E tests in `tests/api_e2e.rs`.

---

## Remaining for Chapter 15.1 (Pre-Deployment Hardening)

| Practice | Current State | Target Fix |
| :--- | :--- | :--- |
| **Newtypes ("Parse, Don't Validate")** | `ToDoItemDto.status: String`, `AuthRequest.email: String`, `password: String` | Use `TaskStatus` enum, validated `UserEmail` newtype, and `secrecy::SecretString` |
| **Opaque 500 Errors** | `NanoServiceError` forwards `e.to_string()` from `sqlx` / `std::io` to HTTP clients | Log internal errors with `tracing::error!` and return a generic 500 message |
| **Fail-Fast Secrets** | `JWT_SECRET` falls back to `"dev_secret_change_me"` | Require `JWT_SECRET` in `Settings` / env and wrap in `SecretString` |
| **Strict CORS** | `Cors::default().allow_any_origin()...` | Restrict origins via `config.toml` |
