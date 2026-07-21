use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use serde::Serialize;
use uuid::Uuid;

use crate::application::services::jwt_service::JwtService;
use crate::shared::errors::app_errors::AppError;

#[derive(Clone)]
pub struct JwtTokenService {
    secret: String,
    expiration_minutes: i64,
}

#[derive(Serialize)]
struct Claims {
    sub: String,
    iat: usize,
    exp: usize,
}

impl JwtTokenService {
    pub fn new(secret: String, expiration_minutes: i64) -> Self {
        Self {
            secret,
            expiration_minutes,
        }
    }
}

impl JwtService for JwtTokenService {
    fn generate_access_token(&self, user_id: Uuid) -> Result<String, AppError> {
        let now = Utc::now();
        let claims = Claims {
            sub: user_id.to_string(),
            iat: now.timestamp() as usize,
            exp: (now + Duration::minutes(self.expiration_minutes)).timestamp() as usize,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(|error| AppError::TokenGeneration(error.to_string()))
    }
}
