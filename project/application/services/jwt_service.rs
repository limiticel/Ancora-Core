use uuid::Uuid;

use crate::shared::errors::app_error::AppError;


pub trait JwtService
{
    fn generate_access_token(&self, user_id: Uuid) -> Result<String, AppError>;
}