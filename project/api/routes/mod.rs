use crate::api::state::AppState;
use axum::Router;

pub mod auth_routes;

pub fn routes(state: AppState) -> Router {
    Router::new().merge(auth_routes::routes()).with_state(state)
}
