use serde::Deserialize;
use std::net::TcpListener;
use todo_auth_data::{cache::SessionCache, storage::AuthStorage};
use todo_core_data::storage::Storage;
use todo_server::{build_server, telemetry};

#[derive(Deserialize)]
struct Settings {
    application: ApplicationSettings,
}

#[derive(Deserialize)]
struct ApplicationSettings {
    host: String,
    port: u16,
}

#[cfg(feature = "postgres")]
async fn init_storages() -> (Storage, AuthStorage) {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to Postgres");

    sqlx::migrate!("../../migrations")
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    (Storage::Postgres(pool.clone()), AuthStorage::Postgres(pool))
}

#[cfg(not(feature = "postgres"))]
async fn init_storages() -> (Storage, AuthStorage) {
    (
        Storage::JsonFile("target/tasks.json".to_string()),
        AuthStorage::JsonFile("target/users.json".to_string()),
    )
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    telemetry::init_telemetry();

    let settings: Settings = config::Config::builder()
        .add_source(config::File::with_name("config"))
        .build()
        .expect("Failed to load config.toml")
        .try_deserialize()
        .expect("Failed to deserialize config.toml");

    let (storage, auth_storage) = init_storages().await;
    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_string());
    let session_cache = SessionCache::new(&redis_url).expect("Failed to create Redis client");

    let addr = format!("{}:{}", settings.application.host, settings.application.port);
    let listener = TcpListener::bind(&addr)?;
    tracing::info!("Listening on http://{addr}");

    build_server(listener, storage, auth_storage, session_cache)?.await
}
