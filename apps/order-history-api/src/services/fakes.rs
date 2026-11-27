//! Repository giả lập trong bộ nhớ — CHỈ dùng cho kiểm thử service (Test Double).
//! Nhờ service phụ thuộc vào trait, ta kiểm thử được logic nghiệp vụ mà không cần Cassandra.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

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
use crate::error::{AppError, AppResult};
use crate::repositories::{
    CasResult, ClusterRepository, CustomerOrdersQuery, CustomerRepository, OrderRepository,
    UserRepository,
};
use crate::util::paging::Page;
use crate::util::time::{order_day, timeuuid_to_datetime};

// ======================================================================= khách hàng

#[derive(Default)]
pub struct InMemoryCustomerRepository {
    customers: Mutex<HashMap<Uuid, Customer>>,
    emails: Mutex<HashMap<String, Uuid>>,
    fail_next_save: Mutex<bool>,
}

impl InMemoryCustomerRepository {
    pub fn insert(&self, c: Customer) {
        self.emails
            .lock()
            .unwrap()
            .insert(c.email.clone(), c.customer_id);
        self.customers.lock().unwrap().insert(c.customer_id, c);
    }
    pub fn fail_next_save(&self) {
        *self.fail_next_save.lock().unwrap() = true;
    }
    pub fn email_owner(&self, email: &str) -> Option<Uuid> {
        self.emails.lock().unwrap().get(email).copied()
    }
}

#[async_trait]
impl CustomerRepository for InMemoryCustomerRepository {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<Customer>> {
        Ok(self.customers.lock().unwrap().get(&id).cloned())
    }
    async fn find_id_by_email(&self, email: &str) -> AppResult<Option<Uuid>> {
        Ok(self.email_owner(email))
    }
    async fn list_page(&self, page_size: i32, _token: Option<&str>) -> AppResult<Page<Customer>> {
        let items = self
            .customers
            .lock()
            .unwrap()
            .values()
            .take(page_size as usize)
            .cloned()
            .collect();
        Ok(Page {
            items,
            next_page_token: None,
        })
    }
    async fn list_all(&self) -> AppResult<Vec<Customer>> {
        Ok(self.customers.lock().unwrap().values().cloned().collect())
    }
    async fn reserve_email(&self, email: &str, customer_id: Uuid, _name: &str) -> AppResult<bool> {
        let mut emails = self.emails.lock().unwrap();
        if emails.contains_key(email) {
            return Ok(false);
        }
        emails.insert(email.to_string(), customer_id);
        Ok(true)
    }
    async fn rename_email_owner(
        &self,
        email: &str,
        customer_id: Uuid,
        _name: &str,
    ) -> AppResult<bool> {
        Ok(self.email_owner(email) == Some(customer_id))
    }
    async fn release_email(&self, email: &str, customer_id: Uuid) -> AppResult<bool> {
        let mut emails = self.emails.lock().unwrap();
        if emails.get(email) == Some(&customer_id) {
            emails.remove(email);
            return Ok(true);
        }
        Ok(false)
    }
    async fn save(&self, c: &Customer) -> AppResult<()> {
        let mut fail = self.fail_next_save.lock().unwrap();
        if *fail {
            *fail = false;
            return Err(AppError::Database("giả lập lỗi ghi".into()));
        }
        self.customers
            .lock()
            .unwrap()
            .insert(c.customer_id, c.clone());
        Ok(())
    }
    async fn delete(&self, id: Uuid) -> AppResult<()> {
        self.customers.lock().unwrap().remove(&id);
        Ok(())
    }
}

// ======================================================================= đơn hàng

#[derive(Default)]
pub struct InMemoryOrderRepository {
    orders: Mutex<HashMap<Uuid, Order>>,
    items: Mutex<HashMap<Uuid, Vec<OrderItem>>>,
    history: Mutex<HashMap<Uuid, Vec<HistoryEvent>>>,
    customers_with_orders: Mutex<HashSet<Uuid>>,
    reject_next_cas: Mutex<Option<String>>,
    failing_syncs: Mutex<u32>,
    sync_calls: Mutex<u32>,
}

impl InMemoryOrderRepository {
    pub fn mark_customer_has_orders(&self, customer_id: Uuid) {
        self.customers_with_orders
            .lock()
            .unwrap()
            .insert(customer_id);
    }
    /// Lần compare-and-set kế tiếp sẽ bị từ chối như thể trạng thái hiện tại là `current`.
    pub fn reject_next_cas(&self, current: &str) {
        *self.reject_next_cas.lock().unwrap() = Some(current.to_string());
    }
    /// `n` lần đồng bộ bản sao kế tiếp sẽ thất bại.
    pub fn fail_next_syncs(&self, n: u32) {
        *self.failing_syncs.lock().unwrap() = n;
        *self.sync_calls.lock().unwrap() = 0;
    }
    pub fn sync_calls(&self) -> u32 {
        *self.sync_calls.lock().unwrap()
    }

    fn take_rejection(&self) -> Option<CasResult> {
        self.reject_next_cas
            .lock()
            .unwrap()
            .take()
            .map(|current| CasResult::Rejected {
                current: Some(current),
            })
    }

    fn record(&self, order_id: Uuid, e: &StatusEvent) {
        let event = HistoryEvent {
            event_id: e.event_id,
            changed_at: timeuuid_to_datetime(e.event_id),
            old_status: e.old_status,
            new_status: e.new_status,
            changed_by: Some(e.changed_by.clone()),
            note: e.note.clone(),
        };
        let mut history = self.history.lock().unwrap();
        let events = history.entry(order_id).or_default();
        events.retain(|x| x.event_id != e.event_id); // idempotent như Cassandra (cùng khóa => ghi đè)
        events.insert(0, event);
    }
}

#[async_trait]
impl OrderRepository for InMemoryOrderRepository {
    async fn find(&self, order_id: Uuid) -> AppResult<Option<Order>> {
        Ok(self.orders.lock().unwrap().get(&order_id).cloned())
    }
    async fn items(&self, order_id: Uuid) -> AppResult<Vec<OrderItem>> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .get(&order_id)
            .cloned()
            .unwrap_or_default())
    }
    async fn history(&self, order_id: Uuid) -> AppResult<Vec<HistoryEvent>> {
        Ok(self
            .history
            .lock()
            .unwrap()
            .get(&order_id)
            .cloned()
            .unwrap_or_default())
    }
    async fn list_by_customer(&self, q: &CustomerOrdersQuery) -> AppResult<Page<CustomerOrder>> {
        let mut items: Vec<CustomerOrder> = self
            .orders
            .lock()
            .unwrap()
            .values()
            .filter(|o| {
                o.customer_id == q.customer_id && o.order_date >= q.from && o.order_date < q.to
            })
            .filter(|o| q.status.is_none_or(|s| s == o.status))
            .map(|o| CustomerOrder {
                customer_id: o.customer_id,
                order_date: o.order_date,
                order_id: o.order_id,
                status: o.status,
                total_amount: o.total_amount,
                item_count: o.item_count,
                payment_method: o.payment_method,
            })
            .collect();
        items.sort_by_key(|o| std::cmp::Reverse(o.order_date));
        Ok(Page {
            items,
            next_page_token: None,
        })
    }
    async fn customer_has_orders(&self, customer_id: Uuid) -> AppResult<bool> {
        let marked = self
            .customers_with_orders
            .lock()
            .unwrap()
            .contains(&customer_id);
        Ok(marked
            || self
                .orders
                .lock()
                .unwrap()
                .values()
                .any(|o| o.customer_id == customer_id))
    }
    async fn list_by_status_day(
        &self,
        status: OrderStatus,
        day: NaiveDate,
        _limit: i32,
    ) -> AppResult<Vec<StatusDayOrder>> {
        Ok(self
            .orders
            .lock()
            .unwrap()
            .values()
            .filter(|o| o.status == status && order_day(o.order_date) == day)
            .map(|o| StatusDayOrder {
                status: o.status,
                order_day: day,
                order_date: o.order_date,
                order_id: o.order_id,
                customer_id: o.customer_id,
                customer_name: o.customer_name.clone(),
                total_amount: o.total_amount,
            })
            .collect())
    }
    async fn count_by_status_day(
        &self,
        status: OrderStatus,
        day: NaiveDate,
    ) -> AppResult<(i64, i64)> {
        let rows = self.list_by_status_day(status, day, i32::MAX).await?;
        Ok((rows.len() as i64, rows.iter().map(|r| r.total_amount).sum()))
    }
    async fn create(
        &self,
        order: &Order,
        items: &[OrderItem],
        first_event: &StatusEvent,
    ) -> AppResult<()> {
        self.orders
            .lock()
            .unwrap()
            .insert(order.order_id, order.clone());
        self.items
            .lock()
            .unwrap()
            .insert(order.order_id, items.to_vec());
        self.record(order.order_id, first_event);
        Ok(())
    }
    async fn compare_and_set_status(
        &self,
        order_id: Uuid,
        expected: OrderStatus,
        new_status: OrderStatus,
        at: DateTime<Utc>,
    ) -> AppResult<CasResult> {
        if let Some(rejected) = self.take_rejection() {
            return Ok(rejected);
        }
        let mut orders = self.orders.lock().unwrap();
        match orders.get_mut(&order_id) {
            Some(o) if o.status == expected => {
                o.status = new_status;
                o.updated_at = Some(at);
                Ok(CasResult::Applied)
            }
            Some(o) => Ok(CasResult::Rejected {
                current: Some(o.status.to_string()),
            }),
            None => Ok(CasResult::Rejected { current: None }),
        }
    }
    async fn sync_status_replicas(
        &self,
        order: &Order,
        _old: OrderStatus,
        event: &StatusEvent,
    ) -> AppResult<()> {
        *self.sync_calls.lock().unwrap() += 1;
        {
            let mut failing = self.failing_syncs.lock().unwrap();
            if *failing > 0 {
                *failing -= 1;
                return Err(AppError::Database("giả lập timeout".into()));
            }
        }
        self.record(order.order_id, event);
        Ok(())
    }
    async fn compare_and_set_details(
        &self,
        order: &Order,
        expected: OrderStatus,
    ) -> AppResult<CasResult> {
        if let Some(rejected) = self.take_rejection() {
            return Ok(rejected);
        }
        let mut orders = self.orders.lock().unwrap();
        match orders.get_mut(&order.order_id) {
            Some(o) if o.status == expected => {
                *o = order.clone();
                Ok(CasResult::Applied)
            }
            _ => Ok(CasResult::Rejected { current: None }),
        }
    }
    async fn sync_payment_replica(&self, _order: &Order) -> AppResult<()> {
        Ok(())
    }
    async fn compare_and_delete(
        &self,
        order_id: Uuid,
        expected: OrderStatus,
    ) -> AppResult<CasResult> {
        let mut orders = self.orders.lock().unwrap();
        if orders.get(&order_id).is_some_and(|o| o.status == expected) {
            orders.remove(&order_id);
            return Ok(CasResult::Applied);
        }
        Ok(CasResult::Rejected { current: None })
    }
    async fn delete_replicas(&self, order: &Order) -> AppResult<()> {
        self.items.lock().unwrap().remove(&order.order_id);
        self.history.lock().unwrap().remove(&order.order_id);
        Ok(())
    }
    async fn rebuild_replicas(&self, _order: &Order) -> AppResult<usize> {
        Ok(OrderStatus::ALL.len() + 2)
    }
}

// ======================================================================= người dùng

#[derive(Default)]
pub struct InMemoryUserRepository {
    users: Mutex<HashMap<String, User>>,
}

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn find(&self, username: &str) -> AppResult<Option<User>> {
        Ok(self.users.lock().unwrap().get(username).cloned())
    }

    async fn list(&self) -> AppResult<Vec<User>> {
        let mut users: Vec<User> = self.users.lock().unwrap().values().cloned().collect();
        users.sort_by(|a, b| a.username.cmp(&b.username));
        Ok(users)
    }

    async fn insert_if_absent(&self, user: &User) -> AppResult<bool> {
        let mut users = self.users.lock().unwrap();
        if users.contains_key(&user.username) {
            return Ok(false);
        }
        users.insert(user.username.clone(), user.clone());
        Ok(true)
    }

    async fn update_if_exists(&self, user: &User) -> AppResult<bool> {
        let mut users = self.users.lock().unwrap();
        match users.get_mut(&user.username) {
            Some(existing) => {
                *existing = user.clone();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn delete_if_exists(&self, username: &str) -> AppResult<bool> {
        Ok(self.users.lock().unwrap().remove(username).is_some())
    }
}

// ======================================================================= cụm

pub struct FakeClusterRepository;

#[async_trait]
impl ClusterRepository for FakeClusterRepository {
    async fn release_version(&self) -> AppResult<String> {
        Ok("5.0-fake".into())
    }

    async fn cluster_info(&self) -> AppResult<ClusterInfo> {
        Err(AppError::internal("không dùng trong kiểm thử"))
    }

    async fn count_rows(&self, _table: &str) -> AppResult<i64> {
        Ok(0)
    }
}
