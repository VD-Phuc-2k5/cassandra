//! Tầng API (HTTP): định tuyến, middleware, Swagger.

pub mod auth;
pub mod dto;
pub mod extract;
pub mod handlers;
pub mod openapi;

#[cfg(test)]
mod tests;

use std::time::Duration;

use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{get, post, put};
use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use self::handlers::{admin, auth as auth_handlers, customers, health, orders, users};
use self::openapi::ApiDoc;
use crate::state::AppState;

const MAX_BODY_BYTES: usize = 5 * 1024 * 1024;

/// Dựng toàn bộ router của ứng dụng.
pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(public_routes())
        .merge(protected_routes(state.clone()))
        .with_state(state)
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(CorsLayer::permissive().max_age(Duration::from_secs(600)))
        .layer(TraceLayer::new_for_http())
}

/// Không cần đăng nhập.
fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(health::health))
        .route("/api/auth/login", post(auth_handlers::login))
}

/// Cần đăng nhập (middleware `require_auth`); quyền ADMIN được kiểm tra bằng extractor `AdminUser`.
fn protected_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/api/auth/me", get(auth_handlers::me))
        .route("/api/products", get(auth_handlers::products))
        // khách hàng
        .route(
            "/api/customers",
            get(customers::list).post(customers::create),
        )
        .route("/api/customers/lookup", get(customers::lookup))
        .route(
            "/api/customers/{id}",
            get(customers::get)
                .put(customers::update)
                .delete(customers::delete),
        )
        .route("/api/customers/{id}/orders", get(customers::orders))
        // đơn hàng
        .route("/api/orders", get(orders::search).post(orders::create))
        .route(
            "/api/orders/{id}",
            get(orders::detail)
                .patch(orders::update)
                .delete(orders::delete),
        )
        .route("/api/orders/{id}/status", post(orders::change_status))
        .route("/api/orders/{id}/history", get(orders::history))
        .route("/api/dashboard", get(orders::dashboard))
        // người dùng
        .route("/api/users", get(users::list).post(users::create))
        .route(
            "/api/users/{username}",
            put(users::update).delete(users::delete),
        )
        // quản trị
        .route("/api/admin/cluster", get(admin::cluster))
        .route("/api/admin/tables/{table}/count", get(admin::count_table))
        .route("/api/admin/orders/{id}/resync", post(admin::resync_order))
        .route(
            "/api/admin/export/customers.csv",
            get(admin::export_customers),
        )
        .route("/api/admin/export/orders.csv", get(admin::export_orders))
        .route("/api/admin/import/customers", post(admin::import_customers))
        .route_layer(middleware::from_fn_with_state(state, auth::require_auth))
}
