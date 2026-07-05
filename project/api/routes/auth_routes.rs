use axum::{routing::{get, post}, Router};

use crate::api::state::AppState;
use crate::api::controllers::auth_controllers;

pub fn routes() -> Router<AppState>
{
    Router::new()
        .route("/auth/health", get(health))
        .route("/auth/login", post(auth_controllers::login))

}


async fn health() -> & 'static str
{
    "auth ok"
}