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
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        let database_config = DatabaseConfig::from_env();
        database_config.url()
    });

    let pool = PgPool::connect(&database_url).await?;

    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET nao definido");
    let jwt_expiration_minutes = std::env::var("JWT_EXPIRATION_MINUTES")
        .unwrap_or_else(|_| "15".to_string())
        .parse()
        .expect("JWT_EXPIRATION_MINUTES invalido");

    let state = AppState {
        pool,
        jwt_secret,
        jwt_expiration_minutes,
    };

    let app = api::routes::routes(state);

    let listener = TcpListener::bind("127.0.0.1:3000").await?;

    axum::serve(listener, app).await?;

    Ok(())
}
