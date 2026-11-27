use axum::extract::State;
use axum::Json;

use crate::api::auth::CurrentUser;
use crate::api::dto::{LoginRequest, LoginResponse, MeResponse};
use crate::api::extract::JsonBody;
use crate::domain::catalog::{Product, PRODUCTS};
use crate::error::{AppResult, ErrorBody};
use crate::state::AppState;

/// Đăng nhập, nhận token.
#[utoipa::path(
    post,
    path = "/api/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, body = LoginResponse),
        (status = 401, description = "Sai tên đăng nhập hoặc mật khẩu", body = ErrorBody),
        (status = 403, description = "Tài khoản bị khóa", body = ErrorBody)
    )
)]
pub async fn login(
    State(state): State<AppState>,
    JsonBody(body): JsonBody<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    let (token, user) = state.users.login(&body.username, &body.password).await?;
    Ok(Json(LoginResponse { token, user }))
}

/// Thông tin người dùng hiện tại.
#[utoipa::path(
    get,
    path = "/api/auth/me",
    tag = "auth",
    security(("bearer_auth" = [])),
    responses((status = 200, body = MeResponse), (status = 401, body = ErrorBody))
)]
pub async fn me(CurrentUser(user): CurrentUser) -> Json<MeResponse> {
    Json(MeResponse {
        username: user.username,
        role: user.role,
    })
}

/// Danh mục sản phẩm (cố định).
#[utoipa::path(
    get,
    path = "/api/products",
    tag = "orders",
    security(("bearer_auth" = [])),
    responses((status = 200, body = Vec<Product>))
)]
pub async fn products() -> Json<&'static [Product]> {
    Json(PRODUCTS)
}
