use crate::{
    jwt::encode_jwt,
    password::{hash_password, verify_password},
};
use serde::{Deserialize, Serialize};
use todo_auth_data::storage::AuthStorage;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
#[serde(try_from = "String")]
pub struct UserEmail(String);

impl TryFrom<String> for UserEmail {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let trimmed = value.trim();
        if trimmed.contains('@') && trimmed.contains('.') {
            Ok(Self(trimmed.to_string()))
        } else {
            Err("Invalid email address".to_string())
        }
    }
}

impl AsRef<str> for UserEmail {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct AuthRequest {
    #[schema(value_type = String)]
    pub email: UserEmail,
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
    let user = storage
        .create_user(req.email.as_ref().to_string(), hash)
        .await?;
    let token = encode_jwt(user.id)?;
    Ok(AuthResponse { token })
}

pub async fn login(
    storage: &AuthStorage,
    req: AuthRequest,
) -> Result<AuthResponse, NanoServiceError> {
    let user = storage.get_by_email(req.email.as_ref()).await?;
    if !verify_password(&req.password, &user.password_hash)? {
        return Err(NanoServiceError::new(
            "Invalid credentials",
            NanoServiceErrorStatus::InvalidInput,
        ));
    }
    let token = encode_jwt(user.id)?;
    Ok(AuthResponse { token })
}
