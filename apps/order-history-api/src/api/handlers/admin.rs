use axum::extract::{Multipart, State};
use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::Json;
use uuid::Uuid;

use crate::api::auth::AdminUser;
use crate::api::dto::{CountResponse, CsvUpload, DayQuery, ResyncResponse};
use crate::api::extract::{PathParam, QueryParams};
use crate::domain::cluster::ClusterInfo;
use crate::error::{AppError, AppResult, ErrorBody};
use crate::services::customer_service::ImportReport;
use crate::state::AppState;

/// Thông tin cụm Cassandra (system.local, system_schema).
#[utoipa::path(
    get,
    path = "/api/admin/cluster",
    tag = "admin",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ClusterInfo), (status = 403, body = ErrorBody))
)]
pub async fn cluster(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> AppResult<Json<ClusterInfo>> {
    Ok(Json(state.admin.cluster_info().await?))
}

/// Đếm số dòng một bảng (COUNT(*) — quét toàn bảng).
#[utoipa::path(
    get,
    path = "/api/admin/tables/{table}/count",
    tag = "admin",
    security(("bearer_auth" = [])),
    params(("table" = String, Path, description = "Tên bảng trong keyspace order_history")),
    responses((status = 200, body = CountResponse), (status = 400, body = ErrorBody))
)]
pub async fn count_table(
    State(state): State<AppState>,
    _admin: AdminUser,
    PathParam(table): PathParam<String>,
) -> AppResult<Json<CountResponse>> {
    let row_count = state.admin.count_rows(&table).await?;
    Ok(Json(CountResponse { table, row_count }))
}

/// Dựng lại bảng nhân bản của một đơn từ bản gốc orders_by_id.
#[utoipa::path(
    post,
    path = "/api/admin/orders/{id}/resync",
    tag = "admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Mã đơn hàng")),
    responses((status = 200, body = ResyncResponse), (status = 404, body = ErrorBody))
)]
pub async fn resync_order(
    State(state): State<AppState>,
    _admin: AdminUser,
    PathParam(order_id): PathParam<Uuid>,
) -> AppResult<Json<ResyncResponse>> {
    let statements_in_batch = state.admin.resync_order(order_id).await?;
    Ok(Json(ResyncResponse {
        order_id,
        statements_in_batch,
    }))
}

/// Xuất toàn bộ khách hàng ra CSV.
#[utoipa::path(
    get,
    path = "/api/admin/export/customers.csv",
    tag = "admin",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "File CSV UTF-8 (có BOM)", content_type = "text/csv", body = String))
)]
pub async fn export_customers(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> AppResult<Response> {
    Ok(csv_download(
        "customers.csv",
        state.admin.export_customers_csv().await?,
    ))
}

/// Xuất đơn của một ngày (mọi trạng thái) ra CSV.
#[utoipa::path(
    get,
    path = "/api/admin/export/orders.csv",
    tag = "admin",
    security(("bearer_auth" = [])),
    params(DayQuery),
    responses((status = 200, description = "File CSV UTF-8 (có BOM)", content_type = "text/csv", body = String))
)]
pub async fn export_orders(
    State(state): State<AppState>,
    _admin: AdminUser,
    QueryParams(q): QueryParams<DayQuery>,
) -> AppResult<Response> {
    let body = state.admin.export_orders_csv(q.day).await?;
    Ok(csv_download(&format!("orders_{}.csv", q.day), body))
}

/// Nhập khách hàng từ CSV (qua tầng nghiệp vụ: kiểm tra, chống trùng email, ghi đủ 2 bảng).
#[utoipa::path(
    post,
    path = "/api/admin/import/customers",
    tag = "admin",
    security(("bearer_auth" = [])),
    request_body(content = CsvUpload, content_type = "multipart/form-data"),
    responses((status = 200, body = ImportReport), (status = 400, body = ErrorBody))
)]
pub async fn import_customers(
    State(state): State<AppState>,
    _admin: AdminUser,
    mut multipart: Multipart,
) -> AppResult<Json<ImportReport>> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::validation(e.to_string()))?
    {
        if field.name() == Some("file") {
            let bytes = field
                .bytes()
                .await
                .map_err(|e| AppError::validation(e.to_string()))?;
            return Ok(Json(state.admin.import_customers_csv(&bytes).await?));
        }
    }
    Err(AppError::validation(
        "Thiếu trường 'file' (multipart/form-data)",
    ))
}

/// Response tải file CSV; thêm BOM UTF-8 để Excel hiển thị đúng tiếng Việt.
fn csv_download(filename: &str, body: String) -> Response {
    let mut response = format!("\u{feff}{body}").into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    if let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    response
}
