//! Tài liệu OpenAPI 3 sinh tự động từ code (utoipa) — hiển thị bằng Swagger UI tại `/swagger-ui`.

use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use super::handlers::{admin, auth, customers, health, orders, users};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Order History API",
        version = "1.0.0",
        description = "Quản lý lịch sử đơn hàng thương mại điện tử trên Apache Cassandra.\n\n\
                       Đăng nhập qua `POST /api/auth/login`, bấm **Authorize** và dán token để gọi các API còn lại."
    ),
    paths(
        health::health,
        auth::login,
        auth::me,
        auth::products,
        customers::list,
        customers::lookup,
        customers::get,
        customers::create,
        customers::update,
        customers::delete,
        customers::orders,
        orders::search,
        orders::detail,
        orders::history,
        orders::create,
        orders::update,
        orders::change_status,
        orders::delete,
        orders::dashboard,
        users::list,
        users::create,
        users::update,
        users::delete,
        admin::cluster,
        admin::count_table,
        admin::resync_order,
        admin::export_customers,
        admin::export_orders,
        admin::import_customers,
    ),
    modifiers(&BearerAuth),
    tags(
        (name = "system", description = "Tình trạng hệ thống"),
        (name = "auth", description = "Đăng nhập"),
        (name = "customers", description = "Khách hàng — customers_by_id, customers_by_email"),
        (name = "orders", description = "Đơn hàng — 5 bảng đơn hàng"),
        (name = "users", description = "Người dùng (ADMIN)"),
        (name = "admin", description = "Quản trị dữ liệu (ADMIN)")
    )
)]
pub struct ApiDoc;

/// Khai báo cơ chế xác thực `bearer_auth` để Swagger UI hiện nút **Authorize**.
struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("HMAC token")
                    .build(),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openapi_document_lists_all_routes() {
        let doc = ApiDoc::openapi();
        let json = serde_json::to_value(&doc).unwrap();
        let paths = json["paths"].as_object().unwrap();
        for p in [
            "/api/health",
            "/api/customers/{id}",
            "/api/orders/{id}/status",
            "/api/admin/import/customers",
        ] {
            assert!(paths.contains_key(p), "thiếu {p}");
        }
        assert!(json["components"]["securitySchemes"]["bearer_auth"].is_object());
        assert!(json["components"]["schemas"]["Customer"].is_object());
    }
}
