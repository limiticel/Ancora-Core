use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::shared::errors::app_errors::AppError;

#[derive(Serialize)]
struct ErrorResponse {
    error: &'static str,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error, message) = match self {
            AppError::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                "invalid_credentials",
                "E-mail ou senha invalidos".to_string(),
            ),
            AppError::Validation(message) => (StatusCode::BAD_REQUEST, "validation_error", message),
            AppError::Repository(details) | AppError::TokenGeneration(details) => {
                eprintln!("authentication error: {details}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "Erro interno do servidor".to_string(),
                )
            }
            AppError::PasswordVerification => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "Erro interno do servidor".to_string(),
            ),
        };

        (status, Json(ErrorResponse { error, message })).into_response()
    }
}
