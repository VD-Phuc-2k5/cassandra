//! Kiểu lỗi thống nhất của toàn ứng dụng và cách chuyển thành HTTP response.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Dữ liệu đầu vào không hợp lệ (400)
    #[error("{0}")]
    Validation(String),
    /// Không tìm thấy tài nguyên (404)
    #[error("{0}")]
    NotFound(String),
    /// Vi phạm quy tắc nghiệp vụ hoặc xung đột cập nhật đồng thời (409)
    #[error("{0}")]
    Conflict(String),
    /// Chưa đăng nhập / token sai (401)
    #[error("{0}")]
    Unauthorized(String),
    /// Không đủ quyền (403)
    #[error("{0}")]
    Forbidden(String),
    /// Lỗi khi làm việc với Cassandra (500 / 503)
    #[error("Lỗi cơ sở dữ liệu: {0}")]
    Database(String),
    /// Lỗi khác (500)
    #[error("{0}")]
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

/// Hình dạng JSON của mọi lỗi trả về client: `{"error": {"code": "...", "message": "..."}}`.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    pub error: ErrorDetail,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorDetail {
    /// Mã lỗi máy đọc được, ví dụ `CONFLICT`
    #[schema(example = "CONFLICT")]
    pub code: &'static str,
    /// Thông báo cho người dùng
    pub message: String,
}

impl AppError {
    // Các hàm tạo ngắn gọn: AppError::not_found("...") thay vì AppError::NotFound("...".to_string())
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }
    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict(msg.into())
    }
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::Unauthorized(msg.into())
    }
    pub fn forbidden(msg: impl Into<String>) -> Self {
        Self::Forbidden(msg.into())
    }
    pub fn internal(msg: impl Into<String>) -> Self {
        Self::Internal(msg.into())
    }

    fn status_and_code(&self) -> (StatusCode, &'static str) {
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

fn is_unavailable(msg: &str) -> bool {
    let lower = msg.to_lowercase();
    ["connection", "unavailable", "timeout"]
        .iter()
        .any(|k| lower.contains(k))
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = self.status_and_code();
        if status.is_server_error() {
            tracing::error!(error = %self, "request failed");
        }
        let body = ErrorBody {
            error: ErrorDetail {
                code,
                message: self.to_string(),
            },
        };
        (status, Json(body)).into_response()
    }
}

/// Cho phép dùng toán tử `?` trực tiếp với lỗi của driver Cassandra:
/// mỗi kiểu lỗi được chuyển thành `AppError::Database`.
macro_rules! impl_from_db_error {
    ($($err:ty),+ $(,)?) => {
        $(
            impl From<$err> for AppError {
                fn from(e: $err) -> Self {
                    AppError::Database(e.to_string())
                }
            }
        )+
    };
}

impl_from_db_error!(
    scylla::errors::ExecutionError,
    scylla::errors::PrepareError,
    scylla::errors::PagerExecutionError,
    scylla::errors::IntoRowsResultError,
    scylla::errors::RowsError,
    scylla::errors::MaybeFirstRowError,
    scylla::errors::DeserializationError,
    scylla::errors::TypeCheckError,
    scylla::errors::NextRowError,
    scylla::errors::UseKeyspaceError,
);

impl From<csv::Error> for AppError {
    fn from(e: csv::Error) -> Self {
        AppError::Internal(format!("CSV: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_errors_to_http_status() {
        assert_eq!(
            AppError::validation("x").status_and_code().0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            AppError::conflict("x").status_and_code().0,
            StatusCode::CONFLICT
        );
        assert_eq!(
            AppError::Database("Connection refused".into())
                .status_and_code()
                .0,
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(
            AppError::Database("Invalid query".into())
                .status_and_code()
                .0,
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
