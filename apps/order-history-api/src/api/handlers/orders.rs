use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::api::auth::{AdminUser, CurrentUser};
use crate::api::dto::{DashboardQuery, OrderSearchQuery};
use crate::api::extract::{JsonBody, PathParam, QueryParams};
use crate::domain::order::{
    ChangeStatusInput, CreateOrderInput, DailyStats, HistoryEvent, OrderDetail, StatusDayOrder,
    UpdateOrderInput,
};
use crate::error::{AppResult, ErrorBody};
use crate::state::AppState;

/// Tìm đơn theo trạng thái + khoảng ngày tạo (bảng orders_by_status_day).
#[utoipa::path(
    get,
    path = "/api/orders",
    tag = "orders",
    security(("bearer_auth" = [])),
    params(OrderSearchQuery),
    responses((status = 200, body = Vec<StatusDayOrder>), (status = 400, body = ErrorBody))
)]
pub async fn search(
    State(state): State<AppState>,
    QueryParams(q): QueryParams<OrderSearchQuery>,
) -> AppResult<Json<Vec<StatusDayOrder>>> {
    let to = q.to.unwrap_or(q.from);
    Ok(Json(
        state.orders.search_by_status(q.status, q.from, to).await?,
    ))
}

/// Chi tiết đơn: thông tin, sản phẩm, lịch sử trạng thái.
#[utoipa::path(
    get,
    path = "/api/orders/{id}",
    tag = "orders",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã đơn hàng")),
    responses((status = 200, body = OrderDetail), (status = 404, body = ErrorBody))
)]
pub async fn detail(
    State(state): State<AppState>,
    PathParam(id): PathParam<Uuid>,
) -> AppResult<Json<OrderDetail>> {
    Ok(Json(state.orders.detail(id).await?))
}

/// Lịch sử trạng thái của đơn, mới nhất trước.
#[utoipa::path(
    get,
    path = "/api/orders/{id}/history",
    tag = "orders",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã đơn hàng")),
    responses((status = 200, body = Vec<HistoryEvent>), (status = 404, body = ErrorBody))
)]
pub async fn history(
    State(state): State<AppState>,
    PathParam(id): PathParam<Uuid>,
) -> AppResult<Json<Vec<HistoryEvent>>> {
    Ok(Json(state.orders.history(id).await?))
}

/// Tạo đơn hàng (1 logged batch ghi 5 bảng).
#[utoipa::path(
    post,
    path = "/api/orders",
    tag = "orders",
    security(("bearer_auth" = [])),
    request_body = CreateOrderInput,
    responses((status = 201, body = OrderDetail), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody))
)]
pub async fn create(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    JsonBody(input): JsonBody<CreateOrderInput>,
) -> AppResult<(StatusCode, Json<OrderDetail>)> {
    Ok((
        StatusCode::CREATED,
        Json(state.orders.create(&input, &user.username).await?),
    ))
}

/// Sửa thông tin giao hàng (chỉ khi PENDING / CONFIRMED).
#[utoipa::path(
    patch,
    path = "/api/orders/{id}",
    tag = "orders",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã đơn hàng")),
    request_body = UpdateOrderInput,
    responses((status = 200, body = OrderDetail), (status = 409, body = ErrorBody))
)]
pub async fn update(
    State(state): State<AppState>,
    PathParam(id): PathParam<Uuid>,
    JsonBody(input): JsonBody<UpdateOrderInput>,
) -> AppResult<Json<OrderDetail>> {
    Ok(Json(state.orders.update(id, &input).await?))
}

/// Ghi nhận trạng thái mới (LWT + logged batch).
#[utoipa::path(
    post,
    path = "/api/orders/{id}/status",
    tag = "orders",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã đơn hàng")),
    request_body = ChangeStatusInput,
    responses(
        (status = 200, body = OrderDetail),
        (status = 409, description = "Chuyển không hợp lệ hoặc bị cập nhật đồng thời", body = ErrorBody)
    )
)]
pub async fn change_status(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    PathParam(id): PathParam<Uuid>,
    JsonBody(input): JsonBody<ChangeStatusInput>,
) -> AppResult<Json<OrderDetail>> {
    Ok(Json(
        state
            .orders
            .change_status(id, &input, &user.username)
            .await?,
    ))
}

/// Xóa đơn (ADMIN; chỉ PENDING / CANCELLED).
#[utoipa::path(
    delete,
    path = "/api/orders/{id}",
    tag = "orders",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã đơn hàng")),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 409, body = ErrorBody))
)]
pub async fn delete(
    State(state): State<AppState>,
    _admin: AdminUser,
    PathParam(id): PathParam<Uuid>,
) -> AppResult<StatusCode> {
    state.orders.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Thống kê số đơn & doanh thu theo ngày × trạng thái.
#[utoipa::path(
    get,
    path = "/api/dashboard",
    tag = "orders",
    security(("bearer_auth" = [])),
    params(DashboardQuery),
    responses((status = 200, body = Vec<DailyStats>))
)]
pub async fn dashboard(
    State(state): State<AppState>,
    QueryParams(q): QueryParams<DashboardQuery>,
) -> AppResult<Json<Vec<DailyStats>>> {
    Ok(Json(state.orders.dashboard(q.day, q.days).await?))
}
