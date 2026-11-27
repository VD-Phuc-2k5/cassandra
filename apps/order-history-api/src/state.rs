//! Composition Root: nơi DUY NHẤT biết cài đặt cụ thể (Cassandra) và "lắp" chúng vào service.
//! Mọi chỗ khác chỉ làm việc qua trait => đổi cài đặt / kiểm thử không phải sửa nghiệp vụ.

use std::sync::Arc;

use crate::config::Config;
use crate::error::AppResult;
use crate::infra::cassandra::Database;
use crate::repositories::cassandra::{
    CassandraClusterRepository, CassandraCustomerRepository, CassandraOrderRepository,
    CassandraUserRepository,
};
use crate::repositories::{
    DynClusterRepository, DynCustomerRepository, DynOrderRepository, DynUserRepository,
};
use crate::services::retry::RetryPolicy;
use crate::services::security::{PasswordHasher, TokenService};
use crate::services::{AdminService, CustomerService, OrderService, UserService};

/// Trạng thái dùng chung cho mọi handler. Clone rẻ vì mọi field đều là `Arc`.
#[derive(Clone)]
pub struct AppState {
    pub customers: Arc<CustomerService>,
    pub orders: Arc<OrderService>,
    pub users: Arc<UserService>,
    pub admin: Arc<AdminService>,
}

/// Bộ repository mà ứng dụng cần — có thể là cài đặt Cassandra (chạy thật) hoặc in-memory (kiểm thử).
pub struct Repositories {
    pub customers: DynCustomerRepository,
    pub orders: DynOrderRepository,
    pub users: DynUserRepository,
    pub cluster: DynClusterRepository,
}

impl Repositories {
    /// Cài đặt Cassandra — prepare toàn bộ câu lệnh ngay khi khởi động (lỗi CQL lộ ra sớm).
    pub async fn cassandra(db: Database, keyspace: String) -> AppResult<Self> {
        Ok(Self {
            customers: Arc::new(CassandraCustomerRepository::new(db.clone()).await?),
            orders: Arc::new(CassandraOrderRepository::new(db.clone()).await?),
            users: Arc::new(CassandraUserRepository::new(db.clone()).await?),
            cluster: Arc::new(CassandraClusterRepository::new(db, keyspace)),
        })
    }
}

impl AppState {
    /// Dựng state chạy thật trên Cassandra.
    pub async fn build(config: &Config, db: Database) -> AppResult<Self> {
        let repos = Repositories::cassandra(db, config.keyspace.clone()).await?;
        Ok(Self::from_repositories(repos, config))
    }

    /// Lắp service từ repository bất kỳ (Dependency Injection qua constructor).
    pub fn from_repositories(repos: Repositories, config: &Config) -> Self {
        let customers = Arc::new(CustomerService::new(
            repos.customers.clone(),
            repos.orders.clone(),
        ));
        let orders = Arc::new(OrderService::new(
            repos.orders,
            repos.customers,
            RetryPolicy::default(),
        ));
        let users = Arc::new(UserService::new(
            repos.users,
            PasswordHasher,
            TokenService::new(config.auth_secret.clone(), config.token_ttl_hours),
        ));
        let admin = Arc::new(AdminService::new(
            repos.cluster,
            customers.clone(),
            orders.clone(),
        ));

        Self {
            customers,
            orders,
            users,
            admin,
        }
    }
}
