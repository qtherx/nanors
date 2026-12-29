use crate::users::schema::UserRow;
use todo_shared::errors::NanoServiceError;

#[derive(Clone)]
pub enum AuthStorage {
    #[cfg(feature = "postgres")]
    Postgres(sqlx::PgPool),
    #[cfg(feature = "json-file")]
    JsonFile(String),
}

impl AuthStorage {
    pub async fn create_user(
        &self,
        email: String,
        password_hash: String,
    ) -> Result<UserRow, NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            AuthStorage::Postgres(pool) => {
                crate::users::transactions::create_user(pool, email, password_hash).await
            }
            #[cfg(feature = "json-file")]
            AuthStorage::JsonFile(path) => {
                let mut users = load_users(path)?;
                if users.iter().any(|u| u.email == email) {
                    return Err(NanoServiceError::new(
                        "User already exists",
                        todo_shared::errors::NanoServiceErrorStatus::InvalidInput,
                    ));
                }
                let user = UserRow {
                    id: uuid::Uuid::now_v7(),
                    email,
                    password_hash,
                };
                users.push(user.clone());
                save_users(path, &users)?;
                Ok(user)
            }
        }
    }

    pub async fn get_by_email(&self, email: &str) -> Result<UserRow, NanoServiceError> {
        match self {
            #[cfg(feature = "postgres")]
            AuthStorage::Postgres(pool) => {
                crate::users::transactions::get_by_email(pool, email).await
            }
            #[cfg(feature = "json-file")]
            AuthStorage::JsonFile(path) => {
                let users = load_users(path)?;
                users
                    .into_iter()
                    .find(|u| u.email == email)
                    .ok_or_else(|| {
                        NanoServiceError::new(
                            "User not found",
                            todo_shared::errors::NanoServiceErrorStatus::NotFound,
                        )
                    })
            }
        }
    }
}

#[cfg(feature = "json-file")]
fn load_users(path: &str) -> Result<Vec<UserRow>, NanoServiceError> {
    use std::fs::OpenOptions;
    use std::io::Read;
    use todo_shared::errors::NanoServiceErrorStatus;

    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

    if contents.trim().is_empty() {
        return Ok(Vec::new());
    }

    serde_json::from_str(&contents)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}

#[cfg(feature = "json-file")]
fn save_users(path: &str, users: &[UserRow]) -> Result<(), NanoServiceError> {
    use std::fs::File;
    use todo_shared::errors::NanoServiceErrorStatus;

    let file = File::create(path)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    serde_json::to_writer_pretty(file, users)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}
