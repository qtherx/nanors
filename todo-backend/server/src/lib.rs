pub mod telemetry;

use actix_cors::Cors;
use actix_web::{App, HttpResponse, HttpServer, Responder, dev::Server, web};
use rust_embed::RustEmbed;
use std::net::TcpListener;
use todo_auth_api::views::auth_views_factory;
use todo_auth_data::{cache::SessionCache, storage::AuthStorage};
use todo_core_api::views::views_factory;
use todo_core_data::storage::Storage;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    info(title = "nanors To-Do API", version = "0.1.0"),
    paths(
        todo_core_api::views::get_all_handler,
        todo_core_api::views::get_by_name_handler,
        todo_core_api::views::create_handler,
        todo_core_api::views::update_handler,
        todo_core_api::views::delete_handler,
        todo_auth_api::views::register_handler,
        todo_auth_api::views::login_handler,
        todo_auth_api::views::logout_handler,
    ),
    components(schemas(
        todo_core_domain::api::ToDoItemDto,
        todo_auth_domain::api::AuthRequest,
        todo_auth_domain::api::AuthResponse,
    ))
)]
struct ApiDoc;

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

async fn health() -> impl Responder {
    HttpResponse::Ok().body("OK")
}

pub fn build_server(
    listener: TcpListener,
    storage: Storage,
    auth_storage: AuthStorage,
    session_cache: SessionCache,
) -> std::io::Result<Server> {
    let storage = web::Data::new(storage);
    let auth_storage = web::Data::new(auth_storage);
    let session_cache = web::Data::new(session_cache);

    let server = HttpServer::new(move || {
        App::new()
            .wrap(tracing_actix_web::TracingLogger::default())
            .app_data(storage.clone())
            .app_data(auth_storage.clone())
            .app_data(session_cache.clone())
            .wrap(
                Cors::default()
                    .allow_any_origin()
                    .allow_any_method()
                    .allow_any_header(),
            )
            .route("/health", web::get().to(health))
            .configure(views_factory)
            .configure(auth_views_factory)
            .service(
                SwaggerUi::new("/docs/{_:.*}").url("/api-docs/openapi.json", ApiDoc::openapi()),
            )
            .route(
                "/",
                web::get().to(|| serve_frontend(web::Path::from("".to_string()))),
            )
            .route("/{filename:.*}", web::get().to(serve_frontend))
    })
    .listen(listener)?
    .run();

    Ok(server)
}
