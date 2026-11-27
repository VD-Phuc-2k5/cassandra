use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::api::dto::HealthResponse;
use crate::state::AppState;

/// Kiểm tra backend còn kết nối được Cassandra.
#[utoipa::path(
    get,
    path = "/api/health",
    tag = "system",
    responses(
        (status = 200, description = "Kết nối Cassandra bình thường", body = HealthResponse),
        (status = 503, description = "Mất kết nối Cassandra", body = HealthResponse)
    )
)]
pub async fn health(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    match state.admin.cassandra_version().await {
        Ok(version) => (
            StatusCode::OK,
            Json(HealthResponse {
                status: "UP",
                cassandra_version: Some(version),
                error: None,
            }),
        ),
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(HealthResponse {
                status: "DOWN",
                cassandra_version: None,
                error: Some(e.to_string()),
            }),
        ),
    }
}
