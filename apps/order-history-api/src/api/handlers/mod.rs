//! Handler HTTP: mỏng nhất có thể — nhận dữ liệu đã được extractor kiểm tra,
//! gọi service, trả JSON. Không chứa quy tắc nghiệp vụ, không truy cập Cassandra.

pub mod admin;
pub mod auth;
pub mod customers;
pub mod health;
pub mod orders;
pub mod users;
