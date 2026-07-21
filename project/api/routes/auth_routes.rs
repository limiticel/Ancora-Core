use axum::{
    Router,
    routing::{get, post},
};

use crate::api::controllers::auth_controllers;
use crate::api::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/health", get(health))
        .route("/auth/login", post(auth_controllers::login))
}

async fn health() -> &'static str {
    "auth ok"
}
