# Chapter 15.1: Z2P Production Hardening Checklist (Pre-Deployment)

Before deploying to AWS / LocalStack in **Chapter 16**, we fix the remaining *Zero to Production in Rust* best-practice gaps:

1. **Newtypes ("Parse, Don't Validate"):**
   - Replace `status: String` in `ToDoItemDto` with `TaskStatus` (`Pending` | `Done`).
   - Add `UserEmail` (validated email newtype) and `secrecy::SecretString` for passwords, `JWT_SECRET`, and `DATABASE_URL` so secrets never leak in `Debug` logs.
2. **Opaque 500 Errors:**
   - Log internal `sqlx` / `std::io` / `serde_json` errors via `tracing::error!` instead of returning `e.to_string()` to HTTP clients.
3. **Fail-Fast Config:**
   - Remove the `"dev_secret_change_me"` fallback for `JWT_SECRET` in production.
4. **Strict CORS:**
   - Replace `Cors::default().allow_any_origin()...` with explicit allowed origins from `config.toml`.
