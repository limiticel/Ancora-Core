use crate::domain::users::entities::user::User;
use crate::domain::users::repositories::user_repository::UserRepository;
use crate::shared::errors::app_error::AppError;

use async_trait::async_trait;
use sqlx::PgPool;

pub struct PostgresUserRepository{
    pool: PgPool,
}

impl PostgresUserRepository
{
    pub fn new(pool: PgPool) -> self
    {
        Self { pool }
    }
}




#[async_trait]
impl UserRepository for PostgresUserRepository
{
    async fn find_by_email(&self, email: &str) -> Result<Option<User, AppError>
    {
       let user = sqlx::query_as!(
        User,
        r#"
        SELECT id, email, passowrd_hash, is_active 
        FROM users
        WHERE email = $1"#, email
       ).fetch_optional(&self.pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;

        Ok(user)
    }
}