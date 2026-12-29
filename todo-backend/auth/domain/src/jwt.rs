use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: Uuid,
    pub exp: usize,
}

fn secret() -> String {
    std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev_secret_change_me".to_string())
}

pub fn encode_jwt(user_id: Uuid) -> Result<String, NanoServiceError> {
    let exp = (OffsetDateTime::now_utc() + Duration::hours(24)).unix_timestamp() as usize;
    let claims = Claims { user_id, exp };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret().as_bytes()),
    )
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}

pub fn decode_jwt(token: &str) -> Result<Claims, NanoServiceError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret().as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::InvalidInput))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jwt_encode_decode_roundtrip() {
        let id = Uuid::now_v7();
        let token = encode_jwt(id).unwrap();
        let claims = decode_jwt(&token).unwrap();
        assert_eq!(claims.user_id, id);
    }
}
