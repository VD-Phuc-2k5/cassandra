use axum::http::StatusCode;

use super::{database::is_unavailable, AppError};

impl AppError {
    pub(crate) fn status_and_code(&self) -> (StatusCode, &'static str) {
        match self {
            Self::Validation(_) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR"),

            Self::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND"),

            Self::Conflict(_) => (StatusCode::CONFLICT, "CONFLICT"),

            Self::Unauthorized(_) => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED"),

            Self::Forbidden(_) => (StatusCode::FORBIDDEN, "FORBIDDEN"),

            Self::Database(msg) if is_unavailable(msg) => {
                (StatusCode::SERVICE_UNAVAILABLE, "DATABASE_UNAVAILABLE")
            }

            Self::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR"),

            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR"),
        }
    }
}
