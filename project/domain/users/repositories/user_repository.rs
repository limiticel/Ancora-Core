use crate::project::domain::users::user::User;
use crate::project::shared::errors::app_errors::AppError;

use async_trait::async_trait;

#[async_trait]
pub trait UserRespository{
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError>;
}