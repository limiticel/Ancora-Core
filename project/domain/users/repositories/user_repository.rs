use crate::domain::users::entities::user::User;
use crate::shared::errors::app_errors::AppError;

use async_trait::async_trait;

#[async_trait]
pub trait UserRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError>;
}
