use serde::{Serialize, Deserialize};
use crate::application::{services::{
            jwt_service::JwtService,
            password_hasher::PasswordHasher}};
use crate::domain::users::repositories::user_repository::UserRepository;
use crate::shared::errors::app_errors::AppError;


#[derive(Deserialize)]
pub struct LoginInput
{
    pub email: String,
    pub password: String,
}


#[derive(Serialize)]
pub struct LoginOutput
{
    pub access_token: String,
}



pub struct LoginUseCase<R, H, J>
where
    R: UserRepository,
    H: PasswordHasher,
    J: JwtService,
{
    user_repository: R,
    password_hasher: H,
    jwt_service: J,
}

impl<R, H, J> LoginUseCase<R, H, J>
where 
    R: UserRepository,
    H: PasswordHasher,
    J: JwtService,
{
    pub fn new(user_repository: R, password_hasher: H, jwt_service: J) -> Self{
        Self{
            user_repository,
            password_hasher,
            jwt_service,
        }
    }

    pub async fn execute(&self, input: LoginInput) -> Result<LoginOutput, AppError>
    {
        let user = self.user_repository
                       .find_by_email(&input.email)
                       .await?
                       .ok_or(AppError::InvalidCredentials)?;
        
        let password_is_valid = self.password_hasher.verify(&input.password, &user.password_hash)?;

        if !password_is_valid
        {
            return Err (AppError::InvalidCredentials);
        }

        let access_token = self.jwt_service.generate_access_token(user.id)?;

        Ok(LoginOutput {access_token})
    }
}