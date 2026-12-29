use actix_web::{HttpResponse, web};
use todo_core_data::storage::Storage;
use todo_core_domain::api::{ToDoItemDto, create, delete, get_all, get_by_name, update};
use todo_shared::errors::NanoServiceError;
use todo_shared::extractors::HeaderToken;

#[utoipa::path(
    get,
    path = "/v1/item/get",
    responses((status = 200, description = "List all tasks", body = [ToDoItemDto]))
)]
pub async fn get_all_handler(
    storage: web::Data<Storage>,
    token: HeaderToken,
) -> Result<HttpResponse, NanoServiceError> {
    let items = get_all(storage.get_ref(), token.user_id).await?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(
    get,
    path = "/v1/item/get/{name}",
    params(("name" = String, Path, description = "Task title")),
    responses((status = 200, description = "Get task by title", body = ToDoItemDto))
)]
pub async fn get_by_name_handler(
    storage: web::Data<Storage>,
    token: HeaderToken,
    path: web::Path<String>,
) -> Result<HttpResponse, NanoServiceError> {
    let name = path.into_inner();
    let item = get_by_name(storage.get_ref(), token.user_id, &name).await?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(
    post,
    path = "/v1/item/create",
    request_body = ToDoItemDto,
    responses((status = 201, description = "Create a task", body = [ToDoItemDto]))
)]
pub async fn create_handler(
    storage: web::Data<Storage>,
    token: HeaderToken,
    body: web::Json<ToDoItemDto>,
) -> Result<HttpResponse, NanoServiceError> {
    let items = create(storage.get_ref(), token.user_id, body.into_inner()).await?;
    Ok(HttpResponse::Created().json(items))
}

#[utoipa::path(
    patch,
    path = "/v1/item/update",
    request_body = ToDoItemDto,
    responses((status = 200, description = "Update a task", body = [ToDoItemDto]))
)]
pub async fn update_handler(
    storage: web::Data<Storage>,
    token: HeaderToken,
    body: web::Json<ToDoItemDto>,
) -> Result<HttpResponse, NanoServiceError> {
    let items = update(storage.get_ref(), token.user_id, body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(
    delete,
    path = "/v1/item/delete/{name}",
    params(("name" = String, Path, description = "Task title")),
    responses((status = 200, description = "Delete a task", body = [ToDoItemDto]))
)]
pub async fn delete_handler(
    storage: web::Data<Storage>,
    token: HeaderToken,
    path: web::Path<String>,
) -> Result<HttpResponse, NanoServiceError> {
    let name = path.into_inner();
    let items = delete(storage.get_ref(), token.user_id, &name).await?;
    Ok(HttpResponse::Ok().json(items))
}

pub fn views_factory(app: &mut web::ServiceConfig) {
    app.service(
        web::scope("/v1/item")
            .route("/get", web::get().to(get_all_handler))
            .route("/get/{name}", web::get().to(get_by_name_handler))
            .route("/create", web::post().to(create_handler))
            .route("/update", web::patch().to(update_handler))
            .route("/delete/{name}", web::delete().to(delete_handler)),
    );
}
