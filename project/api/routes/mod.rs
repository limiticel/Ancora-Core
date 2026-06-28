use axum::Router;
use crate::api::state::AppState;


pub mod auth_routes;

pub fn routes(state: AppState) -> Router
{
    Router::new()
            .merge(auth_routes::routes())
            .with_state(state)
}


