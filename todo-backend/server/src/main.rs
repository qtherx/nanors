use actix_cors::Cors;
use actix_web::{App, HttpResponse, HttpServer, Responder, web};
use rust_embed::RustEmbed;
use serde::Deserialize;
use sqlx::postgres::PgPoolOptions;
use std::env;
use todo_core_api::views::views_factory;

#[derive(Deserialize)]
struct Settings {
    application: ApplicationSettings,
}

#[derive(Deserialize)]
struct ApplicationSettings {
    host: String,
    port: u16,
}

#[derive(RustEmbed)]
#[folder = "../../todo-frontend/dist"]
struct FrontendAssets;

async fn serve_frontend(path: web::Path<String>) -> HttpResponse {
    let filepath = if path.is_empty() {
        "index.html"
    } else {
        path.as_str()
    };

    match FrontendAssets::get(filepath) {
        Some(content) => {
            let mime = mime_guess::from_path(filepath).first_or_octet_stream();
            HttpResponse::Ok()
                .content_type(mime.as_ref())
                .body(content.data.into_owned())
        }
        None => match FrontendAssets::get("index.html") {
            Some(index) => HttpResponse::Ok()
                .content_type("text/html")
                .body(index.data.into_owned()),
            None => HttpResponse::NotFound().body("404 Not Found"),
        },
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    let settings: Settings = config::Config::builder()
        .add_source(config::File::with_name("config"))
        .build()
        .expect("Failed to load config.toml")
        .try_deserialize()
        .expect("Failed to deserialize config.toml");

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to Postgres");

    sqlx::migrate!("../../migrations")
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    let pool_data = web::Data::new(pool);

    HttpServer::new(move || {
        App::new()
            .app_data(pool_data.clone())
            .wrap(
                Cors::default()
                    .allow_any_origin()
                    .allow_any_method()
                    .allow_any_header(),
            )
            .route("/health", web::get().to(health))
            .configure(views_factory)
            .route(
                "/",
                web::get().to(|| serve_frontend(web::Path::from("".to_string()))),
            )
            .route("/{filename:.*}", web::get().to(serve_frontend))
    })
    .bind((settings.application.host, settings.application.port))?
    .run()
    .await
}

async fn health() -> impl Responder {
    HttpResponse::Ok().body("OK")
}
