use actix_cors::Cors;
use actix_web::{App, HttpResponse, HttpServer, Responder, web};
use rust_embed::RustEmbed;
use todo_core_api::views::views_factory;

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
    HttpServer::new(|| {
        App::new()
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
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

async fn health() -> impl Responder {
    HttpResponse::Ok().body("OK")
}
