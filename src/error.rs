use actix_web::{HttpResponse, ResponseError};
use derive_more::Display;
use serde::Serialize;

#[derive(Debug, Display)]
pub enum AppError {
    #[display("Database error: {}", _0)]
    DatabaseError(String),

    #[display("Invalid input: {}", _0)]
    ValidationError(String),

    #[display("Unknown error: {}", _0)]
    Unknown(String),
}

#[derive(Serialize)]
struct ErrorResponse {
    code: u16,
    message: String,
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        let (code, message, status) = match self {
            AppError::DatabaseError(msg) => (
                500,
                msg,
                actix_web::http::StatusCode::BAD_GATEWAY,
            ),
            AppError::ValidationError(msg) => (
                403,
                msg,
                actix_web::http::StatusCode::BAD_REQUEST,
            ),
            AppError::Unknown(msg) => (
                500,
                msg,
                actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            ),
        };

        let error_response = ErrorResponse {
            code: code,
            message: message.to_string(),
        };

        HttpResponse::build(status).json(error_response)
    }
}