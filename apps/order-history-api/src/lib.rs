//! Order History API — quản lý lịch sử đơn hàng trên Apache Cassandra.
//!
//! Kiến trúc phân tầng (Layered / Clean Architecture rút gọn):
//!
//! ```text
//! api (HTTP)  ->  services (nghiệp vụ)  ->  repositories (trait)  <-  repositories::cassandra (CQL)
//!                        |                                                   |
//!                        +---------------------> domain <--------------------+
//! ```
//!
//! * `domain`       : khái niệm nghiệp vụ thuần (không phụ thuộc HTTP hay Cassandra).
//! * `repositories` : trait mô tả "cần lưu/đọc gì" + phần cài đặt bằng Cassandra.
//! * `services`     : quy tắc nghiệp vụ, điều phối ghi nhiều bảng.
//! * `api`          : route, handler, DTO, Swagger/OpenAPI, middleware xác thực.
//! * `infra`        : hạ tầng kết nối Cassandra dùng chung.

pub mod api;
pub mod config;
pub mod domain;
pub mod error;
pub mod infra;
pub mod repositories;
pub mod services;
pub mod state;
pub mod util;
