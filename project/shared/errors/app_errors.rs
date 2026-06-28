

#[derive(Debug)]
pub enum AppError
{
    InvalidCredentials,
    Repository(String),
    passwordVerification,
    TokenGeneration,
    Internal(String),
}


