//! Nghiệp vụ quản trị dữ liệu: thông tin cụm, đếm dòng, export/import CSV, đồng bộ lại.
//! Đóng vai trò Facade: gom các thao tác quản trị về một chỗ cho tầng API.

use std::sync::Arc;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::cluster::ClusterInfo;
use crate::error::AppResult;
use crate::repositories::DynClusterRepository;
use crate::services::csv_io;
use crate::services::customer_service::{CustomerService, ImportReport};
use crate::services::order_service::OrderService;

pub struct AdminService {
    cluster: DynClusterRepository,
    customers: Arc<CustomerService>,
    orders: Arc<OrderService>,
}

impl AdminService {
    pub fn new(
        cluster: DynClusterRepository,
        customers: Arc<CustomerService>,
        orders: Arc<OrderService>,
    ) -> Self {
        Self {
            cluster,
            customers,
            orders,
        }
    }

    pub async fn cassandra_version(&self) -> AppResult<String> {
        self.cluster.release_version().await
    }

    pub async fn cluster_info(&self) -> AppResult<ClusterInfo> {
        self.cluster.cluster_info().await
    }

    pub async fn count_rows(&self, table: &str) -> AppResult<i64> {
        self.cluster.count_rows(table).await
    }

    pub async fn resync_order(&self, order_id: Uuid) -> AppResult<usize> {
        self.orders.resync(order_id).await
    }

    pub async fn export_customers_csv(&self) -> AppResult<String> {
        csv_io::write_customers(&self.customers.list_all().await?)
    }

    pub async fn export_orders_csv(&self, day: NaiveDate) -> AppResult<String> {
        csv_io::write_orders(&self.orders.search_by_status(None, day, day).await?)
    }

    pub async fn import_customers_csv(&self, content: &[u8]) -> AppResult<ImportReport> {
        self.customers.import_csv(content).await
    }
}
