# Chapter 14: Unit Testing

This guide follows **Chapter 14** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our `nanors` workspace in [STRUCTURE.md](file:///home/samandar/Projects/p/nanors/docs/STRUCTURE.md).

**What we're doing and why:**
- Up to now, `cargo test --workspace` runs `0 tests`.
- In Chapter 14, we add fast, isolated unit tests across `todo-shared`, `todo-core-domain`, `todo-core-data` (using temp JSON files), and `todo-auth-domain` (password hashing & JWT roundtrips).

---

## 14.1 Step 1: `todo-shared` Unit Tests

In `todo-backend/shared/src/errors.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_status_codes_correctly() {
        let err = NanoServiceError::new("missing", NanoServiceErrorStatus::NotFound);
        assert_eq!(err.status_code(), StatusCode::NOT_FOUND);
    }
}
```

---

## 14.2 Step 2: `todo-auth-domain` Unit Tests

In `todo-backend/auth/domain/src/password.rs` and `jwt.rs`:
```rust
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
```
And in `jwt.rs`:
```rust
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
```

---

## 14.3 Step 3: `todo-core-data` Unit Tests (`JsonFile`)

In `todo-backend/core/data/src/storage.rs` (using `std::env::temp_dir()` so tests never touch `target/tasks.json`):
```rust
#[cfg(all(test, feature = "json-file"))]
mod tests {
    use super::*;

    #[tokio::test]
    async fn crud_roundtrip_json_file() {
        let path = std::env::temp_dir().join(format!("nanors_test_{}.json", Uuid::now_v7()));
        let storage = Storage::JsonFile(path.to_string_lossy().to_string());
        let user_id = Uuid::now_v7();

        storage.save_one(user_id, "Test".into(), "PENDING".into()).await.unwrap();
        let items = storage.get_all(user_id).await.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Test");

        storage.update_one(user_id, "Test".into(), "DONE".into()).await.unwrap();
        storage.delete_one(user_id, "Test".into()).await.unwrap();
        assert!(storage.get_all(user_id).await.unwrap().is_empty());

        let _ = std::fs::remove_file(path);
    }
}
```
