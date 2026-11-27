//! Tầng Service (Application): quy tắc nghiệp vụ, kiểm tra dữ liệu, điều phối ghi nhiều bảng.
//! Service chỉ phụ thuộc vào các TRAIT trong `repositories` (được "tiêm" vào qua `Arc<dyn ...>`).

pub mod admin_service;
pub mod csv_io;
pub mod customer_service;
pub mod order_service;
pub mod retry;
pub mod security;
pub mod user_service;

#[cfg(test)]
pub(crate) mod fakes;

pub use admin_service::AdminService;
pub use customer_service::CustomerService;
pub use order_service::OrderService;
pub use user_service::UserService;
