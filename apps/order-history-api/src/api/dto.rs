//! DTO (Data Transfer Object) chỉ dùng ở tầng HTTP: tham số query, body đăng nhập,
//! các response nhỏ. Kiểu nghiệp vụ (Customer, Order...) nằm ở `domain`.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::domain::order_status::OrderStatus;
use crate::domain::user::{Role, User};

// ------------------------------------------------------------------ query string

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// Số dòng mỗi trang (1–100, mặc định 20)
    pub page_size: Option<i32>,
    /// Token trang kế tiếp lấy từ response trước
    pub page_token: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct EmailQuery {
    /// Email cần tra cứu
    #[param(example = "mai.lyg@example.vn")]
    pub email: String,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CustomerOrdersQuery {
    /// Từ ngày (YYYY-MM-DD, giờ VN)
    #[param(example = "2026-11-01")]
    pub from: Option<NaiveDate>,
    /// Đến ngày (bao gồm)
    #[param(example = "2026-11-30")]
    pub to: Option<NaiveDate>,
    /// Lọc theo trạng thái (lọc trong 1 partition — ALLOW FILTERING)
    pub status: Option<OrderStatus>,
    pub page_size: Option<i32>,
    pub page_token: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct OrderSearchQuery {
    /// Bỏ trống = mọi trạng thái (tối đa 7 ngày)
    pub status: Option<OrderStatus>,
    /// Từ ngày tạo đơn (YYYY-MM-DD)
    #[param(example = "2026-11-11")]
    pub from: NaiveDate,
    /// Đến ngày (mặc định = from; tối đa 31 ngày khi có status)
    pub to: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DashboardQuery {
    /// Ngày cuối (mặc định hôm nay)
    pub day: Option<NaiveDate>,
    /// Số ngày (1–31, mặc định 7)
    pub days: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DayQuery {
    #[param(example = "2026-11-11")]
    pub day: NaiveDate,
}

// ------------------------------------------------------------------ body / response

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    #[schema(example = "admin")]
    pub username: String,
    #[schema(example = "admin123")]
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    /// Gửi lại trong header `Authorization: Bearer <token>`
    pub token: String,
    pub user: User,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MeResponse {
    pub username: String,
    pub role: Role,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    #[schema(example = "UP")]
    pub status: &'static str,
    pub cassandra_version: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CountResponse {
    pub table: String,
    pub row_count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ResyncResponse {
    pub order_id: uuid::Uuid,
    /// Số câu lệnh trong logged batch đã chạy
    pub statements_in_batch: usize,
}

/// Mô tả form upload CSV cho Swagger (multipart/form-data).
#[derive(ToSchema)]
#[allow(dead_code)] // chỉ dùng để sinh tài liệu OpenAPI
pub struct CsvUpload {
    /// File CSV có header: full_name, email [, customer_id, phone, address, city]
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}
