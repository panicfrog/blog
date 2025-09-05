use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Internal server error")]
    Internal,
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            AppError::Database(_) => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
            AppError::Validation(msg) => (axum::http::StatusCode::BAD_REQUEST, &msg),
            AppError::NotFound(msg) => (axum::http::StatusCode::NOT_FOUND, &msg),
            AppError::Unauthorized => (axum::http::StatusCode::UNAUTHORIZED, "Unauthorized"),
            AppError::Internal => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
        };

        let body = serde_json::json!({
            "success": false,
            "error": error_message,
        });

        (status, axum::Json(body)).into_response()
    }
}