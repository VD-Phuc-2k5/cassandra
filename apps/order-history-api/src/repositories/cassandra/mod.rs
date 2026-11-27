//! Cài đặt các repository trait bằng Apache Cassandra.
//!
//! Mỗi file có hai phần:
//! * `*Row`  : struct ánh xạ đúng 1 dòng CQL (derive `DeserializeRow`, khớp theo TÊN cột).
//! * `Cassandra*Repository`: giữ các prepared statement và cài đặt trait.
//!
//! Row được chuyển sang kiểu Domain bằng `TryFrom` => Domain không phụ thuộc driver.

mod cluster_repo;
mod customer_repo;
mod order_repo;
mod user_repo;

use std::str::FromStr;

pub use cluster_repo::CassandraClusterRepository;
pub use customer_repo::CassandraCustomerRepository;
pub use order_repo::CassandraOrderRepository;
pub use user_repo::CassandraUserRepository;

use crate::error::{AppError, AppResult};

/// Đọc một giá trị "mã chuỗi" lưu trong DB (ví dụ status = 'PENDING') thành enum.
/// Giá trị lạ trong DB là lỗi dữ liệu (500), không phải lỗi người dùng (400).
fn parse_db<T>(raw: &str) -> AppResult<T>
where
    T: FromStr<Err = AppError>,
{
    raw.parse()
        .map_err(|e: AppError| AppError::Database(format!("dữ liệu không hợp lệ trong CSDL: {e}")))
}

fn parse_db_opt<T>(raw: Option<String>) -> AppResult<Option<T>>
where
    T: FromStr<Err = AppError>,
{
    raw.as_deref().map(parse_db).transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::order_status::OrderStatus;

    #[test]
    fn invalid_db_value_is_database_error() {
        assert_eq!(
            parse_db::<OrderStatus>("PENDING").unwrap(),
            OrderStatus::Pending
        );
        assert!(matches!(
            parse_db::<OrderStatus>("???"),
            Err(AppError::Database(_))
        ));
        assert_eq!(parse_db_opt::<OrderStatus>(None).unwrap(), None);
    }
}
