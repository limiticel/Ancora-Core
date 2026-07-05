use crate::shared::errors::app_errors::AppError;


pub trait PasswordHasher
{
    fn verify(
        &self, 
        password: &str,
        passowrd_has: &str,
    ) -> Result<bool, AppError>;
}


pub struct ArgonPasswordHasher;

impl PasswordHasher for ArgonPasswordHasher
{
    fn verify(&self, password: &str, passowrd_hash: &str)-> Result<bool, AppError>{
        true
    }
}