use axum::http::StatusCode;

use super::AppError;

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
