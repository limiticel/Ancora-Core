use axum::{routing::get, Router};

use crate::api::state::AppState;


pub fn routes() -> Router<AppState>
{
    Router::new().route("/auth/health", get(health))
}


async fn health() -> & 'static str
{
    "auth ok"
}