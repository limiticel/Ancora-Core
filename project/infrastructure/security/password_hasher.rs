use crate::application::services::password_hasher::PasswordHasher;
use crate::shared::errors::app_errors::AppError;
use argon2::{Argon2, PasswordHash, PasswordVerifier};

pub struct ArgonPasswordHasher;

impl PasswordHasher for ArgonPasswordHasher {
    fn verify(&self, password: &str, password_hash: &str) -> Result<bool, AppError> {
        let parsed_hash =
            PasswordHash::new(password_hash).map_err(|_| AppError::PasswordVerification)?;

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }
}
