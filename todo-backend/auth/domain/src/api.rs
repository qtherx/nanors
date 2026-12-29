use crate::{
    jwt::encode_jwt,
    password::{hash_password, verify_password},
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use todo_auth_data::users::transactions::{create_user, get_by_email};
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

#[derive(Debug, Deserialize)]
pub struct AuthRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
}

pub async fn register(pool: &PgPool, req: AuthRequest) -> Result<AuthResponse, NanoServiceError> {
    let hash = hash_password(&req.password)?;
    let user = create_user(pool, req.email, hash).await?;
    let token = encode_jwt(user.id)?;
    Ok(AuthResponse { token })
}

pub async fn login(pool: &PgPool, req: AuthRequest) -> Result<AuthResponse, NanoServiceError> {
    let user = get_by_email(pool, &req.email).await?;
    if !verify_password(&req.password, &user.password_hash)? {
        return Err(NanoServiceError::new(
            "Invalid credentials",
            NanoServiceErrorStatus::InvalidInput,
        ));
    }
    let token = encode_jwt(user.id)?;
    Ok(AuthResponse { token })
}
