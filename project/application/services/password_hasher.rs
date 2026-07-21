use crate::shared::errors::app_errors::AppError;

pub trait PasswordHasher {
    fn verify(&self, password: &str, passowrd_has: &str) -> Result<bool, AppError>;
}
