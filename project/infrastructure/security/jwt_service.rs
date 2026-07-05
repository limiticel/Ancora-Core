use uuid::Uuid;

use crate::application::services::jwt_service::JwtService;
use crate::shared::errors::app_errors::AppError;


pub struct JwtTokenService;

impl JwtService for JwtTokenService{
    fn generate_access_token(&self, user_id: Uuid) -> Result <String, AppError>
    {
        Ok(format!("fake-token-for-user{}", user_id))
    }
}