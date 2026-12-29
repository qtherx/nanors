use crate::{
    jwt::encode_jwt,
    password::{hash_password, verify_password},
};
use serde::{Deserialize, Serialize};
use todo_auth_data::storage::AuthStorage;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct AuthRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AuthResponse {
    pub token: String,
}

pub async fn register(
    storage: &AuthStorage,
    req: AuthRequest,
) -> Result<AuthResponse, NanoServiceError> {
    let hash = hash_password(&req.password)?;
    let user = storage.create_user(req.email, hash).await?;
    let token = encode_jwt(user.id)?;
    Ok(AuthResponse { token })
}

pub async fn login(
    storage: &AuthStorage,
    req: AuthRequest,
) -> Result<AuthResponse, NanoServiceError> {
    let user = storage.get_by_email(&req.email).await?;
    if !verify_password(&req.password, &user.password_hash)? {
        return Err(NanoServiceError::new(
            "Invalid credentials",
            NanoServiceErrorStatus::InvalidInput,
        ));
    }
    let token = encode_jwt(user.id)?;
    Ok(AuthResponse { token })
}
