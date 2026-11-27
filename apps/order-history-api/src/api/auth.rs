//! Xác thực ở tầng HTTP:
//! * `require_auth` — middleware kiểm tra header `Authorization: Bearer <token>`.
//! * `CurrentUser` / `AdminUser` — extractor: handler chỉ cần khai báo tham số là có người dùng
//!   đã xác thực (và đã kiểm tra quyền ADMIN), không phải gọi hàm kiểm tra thủ công.

use axum::extract::{FromRequestParts, Request, State};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::Response;

use crate::domain::user::User;
use crate::error::AppError;
use crate::state::AppState;

/// Middleware: xác thực token, gắn `CurrentUser` vào request.
pub async fn require_auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| AppError::unauthorized("Chưa đăng nhập"))?;
    let user = state.users.authenticate(token).await?;
    req.extensions_mut().insert(CurrentUser(user));
    Ok(next.run(req).await)
}

/// Người dùng đã đăng nhập (do middleware gắn vào).
#[derive(Debug, Clone)]
pub struct CurrentUser(pub User);

impl<S: Send + Sync> FromRequestParts<S> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<CurrentUser>()
            .cloned()
            .ok_or_else(|| AppError::unauthorized("Chưa đăng nhập"))
    }
}

/// Người dùng đã đăng nhập VÀ có vai trò ADMIN.
#[derive(Debug, Clone)]
pub struct AdminUser(pub User);

impl<S: Send + Sync> FromRequestParts<S> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let CurrentUser(user) = CurrentUser::from_request_parts(parts, state).await?;
        if !user.is_admin() {
            return Err(AppError::forbidden("Chức năng chỉ dành cho ADMIN"));
        }
        Ok(AdminUser(user))
    }
}
