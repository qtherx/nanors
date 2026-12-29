use actix_web::{HttpResponse, web};
use todo_auth_data::storage::AuthStorage;
use todo_auth_domain::api::{AuthRequest, AuthResponse, login, register};
use todo_shared::errors::NanoServiceError;

#[utoipa::path(
    post,
    path = "/v1/auth/register",
    request_body = AuthRequest,
    responses((status = 201, description = "Register a new user", body = AuthResponse))
)]
pub async fn register_handler(
    storage: web::Data<AuthStorage>,
    body: web::Json<AuthRequest>,
) -> Result<HttpResponse, NanoServiceError> {
    let res = register(storage.get_ref(), body.into_inner()).await?;
    Ok(HttpResponse::Created().json(res))
}

#[utoipa::path(
    post,
    path = "/v1/auth/login",
    request_body = AuthRequest,
    responses((status = 200, description = "Login user", body = AuthResponse))
)]
pub async fn login_handler(
    storage: web::Data<AuthStorage>,
    body: web::Json<AuthRequest>,
) -> Result<HttpResponse, NanoServiceError> {
    let res = login(storage.get_ref(), body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(res))
}

#[utoipa::path(
    post,
    path = "/v1/auth/logout",
    responses((status = 200, description = "Logout user"))
)]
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
