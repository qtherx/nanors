use actix_web::{FromRequest, HttpRequest, dev::Payload};
use jsonwebtoken::{DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};
use std::future::{Ready, ready};
use uuid::Uuid;

use crate::errors::{NanoServiceError, NanoServiceErrorStatus};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: Uuid,
    pub exp: usize,
}

pub struct HeaderToken {
    pub user_id: Uuid,
}

impl FromRequest for HeaderToken {
    type Error = NanoServiceError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let Some(raw) = req
            .headers()
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
        else {
            return ready(Err(NanoServiceError::new(
                "Missing Authorization header",
                NanoServiceErrorStatus::InvalidInput,
            )));
        };

        let token = raw.strip_prefix("Bearer ").unwrap_or(raw);
        let secret =
            std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev_secret_change_me".to_string());

        match decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        ) {
            Ok(data) => ready(Ok(HeaderToken {
                user_id: data.claims.user_id,
            })),
            Err(_) => ready(Err(NanoServiceError::new(
                "Invalid or expired token",
                NanoServiceErrorStatus::InvalidInput,
            ))),
        }
    }
}
