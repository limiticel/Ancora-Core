use uuid::Uuid;

use crate::application::services::jwt_service::JwrService;
use crate::shared::errors::app_erros::AppError;


pub struct JwtTokenService;

impl JwrService for JwtTokenService{
    fn generate_access_token(&self, user_id: Uuid) -> Result <String, AppError>
    {
        Ok(format!("fake-token-for-user{}", user_id))
    }
}