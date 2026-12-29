use std::net::TcpListener;
use todo_auth_data::{cache::SessionCache, storage::AuthStorage};
use todo_core_data::storage::Storage;
use todo_server::build_server;
use uuid::Uuid;

async fn spawn_app() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    let port = listener.local_addr().unwrap().port();

    let id = Uuid::now_v7();
    let tasks_path = std::env::temp_dir().join(format!("nanors_e2e_tasks_{id}.json"));
    let users_path = std::env::temp_dir().join(format!("nanors_e2e_users_{id}.json"));

    let storage = Storage::JsonFile(tasks_path.to_string_lossy().to_string());
    let auth_storage = AuthStorage::JsonFile(users_path.to_string_lossy().to_string());
    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_string());
    let session_cache = SessionCache::new(&redis_url).expect("Failed to create Redis client");

    let server =
        build_server(listener, storage, auth_storage, session_cache).expect("Failed to build");
    tokio::spawn(server);

    format!("http://127.0.0.1:{port}")
}

#[tokio::test]
async fn health_check_works() {
    let base_url = spawn_app().await;
    let res = reqwest::get(format!("{base_url}/health"))
        .await
        .expect("Failed to execute request");
    assert_eq!(res.status(), 200);
}

#[tokio::test]
async fn register_login_and_crud_task_e2e() {
    let base_url = spawn_app().await;
    let client = reqwest::Client::new();
    let email = format!("e2e_{}@test.com", Uuid::now_v7());

    // 1. Register
    let reg_res = client
        .post(format!("{base_url}/v1/auth/register"))
        .json(&serde_json::json!({ "email": email, "password": "secret" }))
        .send()
        .await
        .unwrap();
    assert_eq!(reg_res.status(), 201);

    // 2. Login
    let login_body: serde_json::Value = client
        .post(format!("{base_url}/v1/auth/login"))
        .json(&serde_json::json!({ "email": email, "password": "secret" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let token = login_body["token"].as_str().unwrap();

    // 3. Create task
    let create_res = client
        .post(format!("{base_url}/v1/item/create"))
        .bearer_auth(token)
        .json(&serde_json::json!({ "title": "E2E Task", "status": "PENDING" }))
        .send()
        .await
        .unwrap();
    assert_eq!(create_res.status(), 201);

    // 4. Get all tasks
    let items: serde_json::Value = client
        .get(format!("{base_url}/v1/item/get"))
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(items.as_array().unwrap().len(), 1);

    // 5. Update task
    let update_res = client
        .patch(format!("{base_url}/v1/item/update"))
        .bearer_auth(token)
        .json(&serde_json::json!({ "title": "E2E Task", "status": "DONE" }))
        .send()
        .await
        .unwrap();
    assert_eq!(update_res.status(), 200);

    // 6. Delete task
    let delete_res = client
        .delete(format!("{base_url}/v1/item/delete/E2E%20Task"))
        .bearer_auth(token)
        .send()
        .await
        .unwrap();
    assert_eq!(delete_res.status(), 200);

    // 7. Logout
    let logout_res = client
        .post(format!("{base_url}/v1/auth/logout"))
        .bearer_auth(token)
        .send()
        .await
        .unwrap();
    assert_eq!(logout_res.status(), 200);
}
