#[path = "../config/mod.rs"]
mod config;

#[path = "../api/mod.rs"]
mod api;

#[path = "../application/mod.rs"]
mod application;

#[path = "../domain/mod.rs"]
mod domain;

#[path = "../infrastructure/mod.rs"]
mod infrastructure;

#[path = "../shared/mod.rs"]
mod shared;


use api::state::AppState;
use tokio::net::TcpListener;

use config::database::DatabaseConfig;
use sqlx::PgPool;



#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>
{
    let database_config = DatabaseConfig::from_env();
    let database_url = database_config.url();

    let pool = PgPool::connect(&database_url).await?;

    let state = AppState {pool};

    let app = api::routes::routes(state);

    let listener = TcpListener::bind("127.0.0.1:3000").await?;


    axum::serve(listener, app).await?;

    Ok(())

}