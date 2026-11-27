use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::api::auth::AdminUser;
use crate::api::extract::{JsonBody, PathParam};
use crate::domain::user::{CreateUserInput, UpdateUserInput, User};
use crate::error::{AppResult, ErrorBody};
use crate::state::AppState;

/// Danh sách người dùng (ADMIN).
#[utoipa::path(
    get,
    path = "/api/users",
    tag = "users",
    security(("bearer_auth" = [])),
    responses((status = 200, body = Vec<User>), (status = 403, body = ErrorBody))
)]
pub async fn list(State(state): State<AppState>, _admin: AdminUser) -> AppResult<Json<Vec<User>>> {
    Ok(Json(state.users.list().await?))
}

/// Tạo người dùng (ADMIN).
#[utoipa::path(
    post,
    path = "/api/users",
    tag = "users",
    security(("bearer_auth" = [])),
    request_body = CreateUserInput,
    responses((status = 201, body = User), (status = 409, description = "Trùng tên đăng nhập", body = ErrorBody))
)]
pub async fn create(
    State(state): State<AppState>,
    _admin: AdminUser,
    JsonBody(input): JsonBody<CreateUserInput>,
) -> AppResult<(StatusCode, Json<User>)> {
    Ok((StatusCode::CREATED, Json(state.users.create(&input).await?)))
}

/// Cập nhật người dùng: họ tên, vai trò, khóa/mở, đặt lại mật khẩu (ADMIN).
#[utoipa::path(
    put,
    path = "/api/users/{username}",
    tag = "users",
    security(("bearer_auth" = [])),
    params(("username" = String, Path, description = "Tên đăng nhập")),
    request_body = UpdateUserInput,
    responses((status = 200, body = User), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody))
)]
pub async fn update(
    State(state): State<AppState>,
    AdminUser(me): AdminUser,
    PathParam(username): PathParam<String>,
    JsonBody(input): JsonBody<UpdateUserInput>,
) -> AppResult<Json<User>> {
    Ok(Json(
        state.users.update(&username, &input, &me.username).await?,
    ))
}

/// Xóa người dùng (ADMIN; không tự xóa chính mình).
#[utoipa::path(
    delete,
    path = "/api/users/{username}",
    tag = "users",
    security(("bearer_auth" = [])),
    params(("username" = String, Path, description = "Tên đăng nhập")),
    responses((status = 204), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody))
)]
pub async fn delete(
    State(state): State<AppState>,
    AdminUser(me): AdminUser,
    PathParam(username): PathParam<String>,
) -> AppResult<StatusCode> {
    state.users.delete(&username, &me.username).await?;
    Ok(StatusCode::NO_CONTENT)
}
