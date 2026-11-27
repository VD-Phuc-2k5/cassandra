use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::api::dto::{CustomerOrdersQuery, EmailQuery, PageQuery};
use crate::api::extract::{JsonBody, PathParam, QueryParams};
use crate::domain::customer::{Customer, CustomerInput};
use crate::domain::order::CustomerOrder;
use crate::error::{AppResult, ErrorBody};
use crate::services::order_service::CustomerOrderFilter;
use crate::state::AppState;
use crate::util::paging::Page;

/// Danh sách khách hàng (phân trang bằng paging state của Cassandra).
#[utoipa::path(
    get,
    path = "/api/customers",
    tag = "customers",
    security(("bearer_auth" = [])),
    params(PageQuery),
    responses((status = 200, body = Page<Customer>), (status = 400, body = ErrorBody))
)]
pub async fn list(
    State(state): State<AppState>,
    QueryParams(q): QueryParams<PageQuery>,
) -> AppResult<Json<Page<Customer>>> {
    Ok(Json(
        state
            .customers
            .list(q.page_size, q.page_token.as_deref())
            .await?,
    ))
}

/// Tra cứu khách hàng theo email (bảng customers_by_email).
#[utoipa::path(
    get,
    path = "/api/customers/lookup",
    tag = "customers",
    security(("bearer_auth" = [])),
    params(EmailQuery),
    responses((status = 200, body = Customer), (status = 404, body = ErrorBody))
)]
pub async fn lookup(
    State(state): State<AppState>,
    QueryParams(q): QueryParams<EmailQuery>,
) -> AppResult<Json<Customer>> {
    Ok(Json(state.customers.find_by_email(&q.email).await?))
}

/// Chi tiết khách hàng.
#[utoipa::path(
    get,
    path = "/api/customers/{id}",
    tag = "customers",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã khách hàng")),
    responses((status = 200, body = Customer), (status = 404, body = ErrorBody))
)]
pub async fn get(
    State(state): State<AppState>,
    PathParam(id): PathParam<Uuid>,
) -> AppResult<Json<Customer>> {
    Ok(Json(state.customers.get(id).await?))
}

/// Thêm khách hàng (email duy nhất nhờ LWT).
#[utoipa::path(
    post,
    path = "/api/customers",
    tag = "customers",
    security(("bearer_auth" = [])),
    request_body = CustomerInput,
    responses(
        (status = 201, body = Customer),
        (status = 400, body = ErrorBody),
        (status = 409, description = "Email đã được sử dụng", body = ErrorBody)
    )
)]
pub async fn create(
    State(state): State<AppState>,
    JsonBody(input): JsonBody<CustomerInput>,
) -> AppResult<(StatusCode, Json<Customer>)> {
    Ok((
        StatusCode::CREATED,
        Json(state.customers.create(&input).await?),
    ))
}

/// Cập nhật khách hàng.
#[utoipa::path(
    put,
    path = "/api/customers/{id}",
    tag = "customers",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã khách hàng")),
    request_body = CustomerInput,
    responses((status = 200, body = Customer), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody))
)]
pub async fn update(
    State(state): State<AppState>,
    PathParam(id): PathParam<Uuid>,
    JsonBody(input): JsonBody<CustomerInput>,
) -> AppResult<Json<Customer>> {
    Ok(Json(state.customers.update(id, &input).await?))
}

/// Xóa khách hàng (chỉ khi chưa có đơn).
#[utoipa::path(
    delete,
    path = "/api/customers/{id}",
    tag = "customers",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã khách hàng")),
    responses((status = 204), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody))
)]
pub async fn delete(
    State(state): State<AppState>,
    PathParam(id): PathParam<Uuid>,
) -> AppResult<StatusCode> {
    state.customers.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Đơn của khách hàng, mới nhất trước (bảng orders_by_customer).
#[utoipa::path(
    get,
    path = "/api/customers/{id}/orders",
    tag = "customers",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã khách hàng"), CustomerOrdersQuery),
    responses((status = 200, body = Page<CustomerOrder>), (status = 404, body = ErrorBody))
)]
pub async fn orders(
    State(state): State<AppState>,
    PathParam(id): PathParam<Uuid>,
    QueryParams(q): QueryParams<CustomerOrdersQuery>,
) -> AppResult<Json<Page<CustomerOrder>>> {
    let filter = CustomerOrderFilter {
        from: q.from,
        to: q.to,
        status: q.status,
        page_size: q.page_size,
        page_token: q.page_token,
    };
    Ok(Json(state.orders.list_by_customer(id, filter).await?))
}
