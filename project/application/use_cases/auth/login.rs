use crate::application::services::{jwt_service::JwtService, password_hasher::PasswordHasher};
use crate::domain::users::repositories::user_repository::UserRepository;
use crate::shared::errors::app_errors::AppError;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginOutput {
    pub access_token: String,
    pub token_type: &'static str,
    pub user_id: uuid::Uuid,
    pub email: String,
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
    pub fn new(user_repository: R, password_hasher: H, jwt_service: J) -> Self {
        Self {
            user_repository,
            password_hasher,
            jwt_service,
        }
    }

    pub async fn execute(&self, input: LoginInput) -> Result<LoginOutput, AppError> {
        let email = input.email.trim();
        if email.is_empty() || input.password.is_empty() {
            return Err(AppError::Validation(
                "E-mail e senha sao obrigatorios".to_string(),
            ));
        }

        let user = self
            .user_repository
            .find_by_email(email)
            .await?
            .ok_or(AppError::InvalidCredentials)?;

        if !user.is_active {
            return Err(AppError::InvalidCredentials);
        }

        let password_is_valid = self
            .password_hasher
            .verify(&input.password, &user.password_hash)?;

        if !password_is_valid {
            return Err(AppError::InvalidCredentials);
        }

        let access_token = self.jwt_service.generate_access_token(user.id)?;

        Ok(LoginOutput {
            access_token,
            token_type: "Bearer",
            user_id: user.id,
            email: user.email,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::users::entities::user::User;
    use async_trait::async_trait;
    use uuid::Uuid;

    struct UserRepositoryStub {
        exists: bool,
        active: bool,
    }

    #[async_trait]
    impl UserRepository for UserRepositoryStub {
        async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
            assert_eq!(email, "cliente@ancora.com");
            Ok(self.exists.then(|| User {
                id: Uuid::nil(),
                email: email.to_string(),
                password_hash: "hash".to_string(),
                is_active: self.active,
            }))
        }
    }

    struct PasswordHasherStub(bool);

    impl PasswordHasher for PasswordHasherStub {
        fn verify(&self, password: &str, password_hash: &str) -> Result<bool, AppError> {
            assert_eq!(password, "senha-correta");
            assert_eq!(password_hash, "hash");
            Ok(self.0)
        }
    }

    struct JwtServiceStub;

    impl JwtService for JwtServiceStub {
        fn generate_access_token(&self, user_id: Uuid) -> Result<String, AppError> {
            assert_eq!(user_id, Uuid::nil());
            Ok("token-assinado".to_string())
        }
    }

    fn input() -> LoginInput {
        LoginInput {
            email: "  cliente@ancora.com  ".to_string(),
            password: "senha-correta".to_string(),
        }
    }

    #[tokio::test]
    async fn returns_token_for_valid_credentials() {
        let use_case = LoginUseCase::new(
            UserRepositoryStub {
                exists: true,
                active: true,
            },
            PasswordHasherStub(true),
            JwtServiceStub,
        );
        let output = use_case.execute(input()).await.unwrap();
        assert_eq!(output.access_token, "token-assinado");
        assert_eq!(output.token_type, "Bearer");
        assert_eq!(output.email, "cliente@ancora.com");
    }

    #[tokio::test]
    async fn rejects_wrong_password() {
        let use_case = LoginUseCase::new(
            UserRepositoryStub {
                exists: true,
                active: true,
            },
            PasswordHasherStub(false),
            JwtServiceStub,
        );
        assert!(matches!(
            use_case.execute(input()).await,
            Err(AppError::InvalidCredentials)
        ));
    }

    #[tokio::test]
    async fn rejects_unknown_or_inactive_user() {
        for repository in [
            UserRepositoryStub {
                exists: false,
                active: true,
            },
            UserRepositoryStub {
                exists: true,
                active: false,
            },
        ] {
            let use_case = LoginUseCase::new(repository, PasswordHasherStub(true), JwtServiceStub);
            assert!(matches!(
                use_case.execute(input()).await,
                Err(AppError::InvalidCredentials)
            ));
        }
    }

    #[tokio::test]
    async fn validates_required_fields() {
        let use_case = LoginUseCase::new(
            UserRepositoryStub {
                exists: true,
                active: true,
            },
            PasswordHasherStub(true),
            JwtServiceStub,
        );
        let result = use_case
            .execute(LoginInput {
                email: " ".into(),
                password: "".into(),
            })
            .await;
        assert!(matches!(result, Err(AppError::Validation(_))));
    }
}
