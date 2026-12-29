# Chapter 13: Observability Through Logging

This guide follows **Chapter 13** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our `nanors` workspace in [STRUCTURE.md](file:///home/samandar/Projects/p/nanors/docs/STRUCTURE.md) using **`tracing`** + **`tracing-actix-web`** (the Z2P standard).

**What we're doing and why:**
- Right now, `todo-server` is silent—you can't see incoming HTTP requests, latency, status codes, or why a `500` happened.
- In Chapter 13, we add structured logging (`tracing`, `tracing-subscriber`, `tracing-actix-web`) so every request gets a span, latency, and status code.

---

## 13.1 Step 1: `Cargo.toml` & Dependencies

### Root `Cargo.toml`
```toml
tracing = "0.1"
tracing-actix-web = "0.7"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

### `todo-backend/server/Cargo.toml`
```toml
tracing.workspace = true
tracing-actix-web.workspace = true
tracing-subscriber.workspace = true
```

---

## 13.2 Step 2: Telemetry Module (`todo-backend/server/src/telemetry.rs`)

```rust
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

pub fn init_telemetry() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,actix_web=info,sqlx=warn"));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().compact())
        .init();
}
```

---

## 13.3 Step 3: Wire `TracingLogger` in `todo-backend/server/src/main.rs`

1. Call `telemetry::init_telemetry();` at the start of `main()`.
2. Add `.wrap(tracing_actix_web::TracingLogger::default())` to `App::new()`.
3. Log startup info: `tracing::info!("Listening on {}:{}", host, port);`.
