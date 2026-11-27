//! Thông tin cụm Cassandra hiển thị ở trang quản trị.

use std::collections::HashMap;

use serde::Serialize;
use utoipa::ToSchema;

/// Danh sách trắng các bảng của ứng dụng (dùng cho chức năng đếm dòng).
pub const APP_TABLES: [&str; 8] = [
    "customers_by_id",
    "customers_by_email",
    "orders_by_customer",
    "orders_by_id",
    "order_items_by_order",
    "order_history_by_order",
    "orders_by_status_day",
    "users_by_username",
];

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LocalNode {
    pub cluster_name: Option<String>,
    pub release_version: Option<String>,
    pub data_center: Option<String>,
    pub rack: Option<String>,
    pub partitioner: Option<String>,
    pub cql_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TableInfo {
    pub table_name: String,
    pub comment: Option<String>,
    pub default_time_to_live: Option<i32>,
    pub gc_grace_seconds: Option<i32>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ClusterInfo {
    pub local: Option<LocalNode>,
    /// Số node trong cụm (tính cả node đang kết nối)
    pub node_count: usize,
    pub keyspace: String,
    pub replication: HashMap<String, String>,
    pub tables: Vec<TableInfo>,
    /// Consistency level mặc định của ứng dụng
    pub app_consistency: String,
}
