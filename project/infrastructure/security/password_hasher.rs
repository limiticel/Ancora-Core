use crate::application::services::password_hasher::PasswordHasher;
use crate::shared::errors::app_errors::AppError;


pub struct ArgonPasswordHasher;


impl PasswordHasher for ArgonPasswordHasher
{
    fn verify(&self, password: &str, password_hash: &str) -> Result<bool, AppError>
    {
        Ok(password == password_hash)
    }
}