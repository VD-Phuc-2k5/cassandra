//! Repository pattern: tầng Service chỉ biết các TRAIT dưới đây ("cần lưu/đọc gì"),
//! không biết dữ liệu nằm ở Cassandra hay ở đâu ("lưu/đọc thế nào").
//!
//! Lợi ích (Dependency Inversion Principle):
//! * Service kiểm thử được bằng repository giả lập trong bộ nhớ, không cần Cassandra.
//! * Đổi cách lưu trữ chỉ cần viết cài đặt mới cho trait.

use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::domain::cluster::ClusterInfo;
use crate::domain::customer::Customer;
use crate::domain::order::{
    CustomerOrder, HistoryEvent, Order, OrderItem, StatusDayOrder, StatusEvent,
};
use crate::domain::order_status::OrderStatus;
use crate::domain::user::User;
use crate::error::AppResult;
use crate::util::paging::Page;

pub mod cassandra;

/// Kết quả của thao tác "so sánh rồi mới ghi" (compare-and-set).
#[derive(Debug, Clone, PartialEq)]
pub enum CasResult {
    /// Điều kiện đúng, đã ghi.
    Applied,
    /// Điều kiện sai — kèm giá trị hiện tại (nếu có) để báo cho người dùng.
    Rejected { current: Option<String> },
}

impl CasResult {
    pub fn is_applied(&self) -> bool {
        matches!(self, CasResult::Applied)
    }
}

/// Tham số truy vấn đơn của một khách hàng.
#[derive(Debug, Clone)]
pub struct CustomerOrdersQuery {
    pub customer_id: Uuid,
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub status: Option<OrderStatus>,
    pub page_size: i32,
    pub page_token: Option<String>,
}

#[async_trait]
pub trait CustomerRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<Customer>>;
    async fn find_id_by_email(&self, email: &str) -> AppResult<Option<Uuid>>;
    async fn list_page(
        &self,
        page_size: i32,
        page_token: Option<&str>,
    ) -> AppResult<Page<Customer>>;
    async fn list_all(&self) -> AppResult<Vec<Customer>>;
    /// Giữ chỗ email (duy nhất). `false` nếu email đã có chủ.
    async fn reserve_email(
        &self,
        email: &str,
        customer_id: Uuid,
        full_name: &str,
    ) -> AppResult<bool>;
    /// Cập nhật tên trên bản ghi email — chỉ khi email vẫn thuộc khách hàng này.
    async fn rename_email_owner(
        &self,
        email: &str,
        customer_id: Uuid,
        full_name: &str,
    ) -> AppResult<bool>;
    /// Trả email về trạng thái tự do — chỉ khi email đang thuộc khách hàng này.
    async fn release_email(&self, email: &str, customer_id: Uuid) -> AppResult<bool>;
    async fn save(&self, customer: &Customer) -> AppResult<()>;
    async fn delete(&self, id: Uuid) -> AppResult<()>;
}

#[async_trait]
pub trait OrderRepository: Send + Sync {
    // ---- đọc
    async fn find(&self, order_id: Uuid) -> AppResult<Option<Order>>;
    async fn items(&self, order_id: Uuid) -> AppResult<Vec<OrderItem>>;
    async fn history(&self, order_id: Uuid) -> AppResult<Vec<HistoryEvent>>;
    async fn list_by_customer(&self, query: &CustomerOrdersQuery)
        -> AppResult<Page<CustomerOrder>>;
    async fn customer_has_orders(&self, customer_id: Uuid) -> AppResult<bool>;
    async fn list_by_status_day(
        &self,
        status: OrderStatus,
        day: NaiveDate,
        limit: i32,
    ) -> AppResult<Vec<StatusDayOrder>>;
    /// (số đơn, tổng tiền) của một partition (status, day).
    async fn count_by_status_day(
        &self,
        status: OrderStatus,
        day: NaiveDate,
    ) -> AppResult<(i64, i64)>;

    // ---- ghi
    /// Ghi đơn mới vào mọi bảng (một logged batch).
    async fn create(
        &self,
        order: &Order,
        items: &[OrderItem],
        first_event: &StatusEvent,
    ) -> AppResult<()>;
    /// Đổi trạng thái trên bản gốc nếu trạng thái hiện tại đúng là `expected`.
    async fn compare_and_set_status(
        &self,
        order_id: Uuid,
        expected: OrderStatus,
        new_status: OrderStatus,
        at: DateTime<Utc>,
    ) -> AppResult<CasResult>;
    /// Đồng bộ các bảng nhân bản sau khi đổi trạng thái + ghi lịch sử (idempotent).
    async fn sync_status_replicas(
        &self,
        order: &Order,
        old_status: OrderStatus,
        event: &StatusEvent,
    ) -> AppResult<()>;
    /// Sửa thông tin giao hàng trên bản gốc nếu trạng thái chưa đổi.
    async fn compare_and_set_details(
        &self,
        order: &Order,
        expected: OrderStatus,
    ) -> AppResult<CasResult>;
    async fn sync_payment_replica(&self, order: &Order) -> AppResult<()>;
    /// Xóa bản gốc nếu trạng thái chưa đổi.
    async fn compare_and_delete(
        &self,
        order_id: Uuid,
        expected: OrderStatus,
    ) -> AppResult<CasResult>;
    /// Xóa mọi bản sao còn lại của đơn (idempotent).
    async fn delete_replicas(&self, order: &Order) -> AppResult<()>;
    /// Dựng lại bản sao từ bản gốc. Trả về số câu lệnh trong batch.
    async fn rebuild_replicas(&self, order: &Order) -> AppResult<usize>;
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find(&self, username: &str) -> AppResult<Option<User>>;
    async fn list(&self) -> AppResult<Vec<User>>;
    /// `false` nếu username đã tồn tại.
    async fn insert_if_absent(&self, user: &User) -> AppResult<bool>;
    /// `false` nếu username không tồn tại.
    async fn update_if_exists(&self, user: &User) -> AppResult<bool>;
    async fn delete_if_exists(&self, username: &str) -> AppResult<bool>;
}

/// Đọc metadata của cụm (system tables) — phục vụ trang quản trị.
#[async_trait]
pub trait ClusterRepository: Send + Sync {
    async fn release_version(&self) -> AppResult<String>;
    async fn cluster_info(&self) -> AppResult<ClusterInfo>;
    async fn count_rows(&self, table: &str) -> AppResult<i64>;
}

// Bí danh kiểu cho gọn khi khai báo field trong service.
pub type DynCustomerRepository = Arc<dyn CustomerRepository>;
pub type DynOrderRepository = Arc<dyn OrderRepository>;
pub type DynUserRepository = Arc<dyn UserRepository>;
pub type DynClusterRepository = Arc<dyn ClusterRepository>;
