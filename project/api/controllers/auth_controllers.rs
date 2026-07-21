use axum::{Json, extract::State};

use crate::api::state::AppState;
use crate::application::use_cases::auth::login::{LoginInput, LoginOutput, LoginUseCase};
use crate::infrastructure::repositories::postgres_user_repository::PostgresUserRepository;
use crate::infrastructure::security::jwt_service::JwtTokenService;
use crate::infrastructure::security::password_hasher::ArgonPasswordHasher;
use crate::shared::errors::app_errors::AppError;

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> Result<Json<LoginOutput>, AppError> {
    let user_repository = PostgresUserRepository::new(state.pool.clone());
    let password_haser = ArgonPasswordHasher;
    let jwt_service = JwtTokenService::new(state.jwt_secret.clone(), state.jwt_expiration_minutes);

    let login_use_case = LoginUseCase::new(user_repository, password_haser, jwt_service);

    let output = login_use_case.execute(input).await?;

    Ok(Json(output))
}
