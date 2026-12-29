use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub fn hash_password(password: &str) -> Result<String, NanoServiceError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, NanoServiceError> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_and_verify_password() {
        let hash = hash_password("super_secret").unwrap();
        assert!(verify_password("super_secret", &hash).unwrap());
        assert!(!verify_password("wrong", &hash).unwrap());
    }
}
