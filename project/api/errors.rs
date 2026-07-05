use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};


use serde::Serialize;

use crate::shared::errors::app_errors::app_errors::AppError;

#[derive(Serialize)]