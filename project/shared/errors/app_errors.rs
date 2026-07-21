#[derive(Debug)]
pub enum AppError {
    InvalidCredentials,
    Repository(String),
    PasswordVerification,
    TokenGeneration(String),
    Validation(String),
}
