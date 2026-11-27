//! Repository đơn hàng: 5 bảng `orders_by_id`, `orders_by_customer`, `orders_by_status_day`,
//! `order_items_by_order`, `order_history_by_order`.
//!
//! Mọi thao tác ghi "nhiều bảng" nằm gọn trong một phương thức dùng đúng MỘT logged batch.

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use scylla::statement::prepared::PreparedStatement;
use scylla::value::CqlTimeuuid;
use scylla::DeserializeRow;
use uuid::Uuid;

use super::{parse_db, parse_db_opt};
use crate::domain::order::{
    CustomerOrder, HistoryEvent, Order, OrderItem, StatusDayOrder, StatusEvent,
};
use crate::domain::order_status::OrderStatus;
use crate::error::{AppError, AppResult};
use crate::infra::cassandra::{BatchBuilder, Database, LwtOutcome};
use crate::repositories::{CasResult, CustomerOrdersQuery, OrderRepository};
use crate::util::paging::{self, Page};
use crate::util::time::{order_day, timeuuid_to_datetime};

const ORDER_COLS: &str =
    "order_id, customer_id, customer_name, order_date, status, total_amount, item_count, \
                          payment_method, shipping_address, note, updated_at";
const CUSTOMER_ORDER_COLS: &str =
    "customer_id, order_date, order_id, status, total_amount, item_count, payment_method";
const STATUS_DAY_COLS: &str =
    "status, order_day, order_date, order_id, customer_id, customer_name, total_amount";
const ITEM_COLS: &str =
    "order_id, line_no, product_id, product_name, unit_price, quantity, line_total";
const HISTORY_COLS: &str = "order_id, event_id, old_status, new_status, changed_by, note";

// ======================================================================= Rows

#[derive(DeserializeRow)]
struct OrderRow {
    order_id: Uuid,
    customer_id: Uuid,
    customer_name: Option<String>,
    order_date: DateTime<Utc>,
    status: String,
    total_amount: i64,
    item_count: i32,
    payment_method: Option<String>,
    shipping_address: Option<String>,
    note: Option<String>,
    updated_at: Option<DateTime<Utc>>,
}

impl TryFrom<OrderRow> for Order {
    type Error = AppError;

    fn try_from(r: OrderRow) -> AppResult<Self> {
        Ok(Order {
            order_id: r.order_id,
            customer_id: r.customer_id,
            customer_name: r.customer_name,
            order_date: r.order_date,
            status: parse_db(&r.status)?,
            total_amount: r.total_amount,
            item_count: r.item_count,
            payment_method: parse_db_opt(r.payment_method)?,
            shipping_address: r.shipping_address,
            note: r.note,
            updated_at: r.updated_at,
        })
    }
}

#[derive(DeserializeRow)]
struct CustomerOrderRow {
    customer_id: Uuid,
    order_date: DateTime<Utc>,
    order_id: Uuid,
    status: String,
    total_amount: i64,
    item_count: i32,
    payment_method: Option<String>,
}

impl TryFrom<CustomerOrderRow> for CustomerOrder {
    type Error = AppError;

    fn try_from(r: CustomerOrderRow) -> AppResult<Self> {
        Ok(CustomerOrder {
            customer_id: r.customer_id,
            order_date: r.order_date,
            order_id: r.order_id,
            status: parse_db(&r.status)?,
            total_amount: r.total_amount,
            item_count: r.item_count,
            payment_method: parse_db_opt(r.payment_method)?,
        })
    }
}

#[derive(DeserializeRow)]
struct StatusDayRow {
    status: String,
    order_day: NaiveDate,
    order_date: DateTime<Utc>,
    order_id: Uuid,
    customer_id: Uuid,
    customer_name: Option<String>,
    total_amount: i64,
}

impl TryFrom<StatusDayRow> for StatusDayOrder {
    type Error = AppError;

    fn try_from(r: StatusDayRow) -> AppResult<Self> {
        Ok(StatusDayOrder {
            status: parse_db(&r.status)?,
            order_day: r.order_day,
            order_date: r.order_date,
            order_id: r.order_id,
            customer_id: r.customer_id,
            customer_name: r.customer_name,
            total_amount: r.total_amount,
        })
    }
}

#[derive(DeserializeRow)]
struct ItemRow {
    order_id: Uuid,
    line_no: i32,
    product_id: String,
    product_name: String,
    unit_price: i64,
    quantity: i32,
    line_total: i64,
}

impl From<ItemRow> for OrderItem {
    fn from(r: ItemRow) -> Self {
        OrderItem {
            order_id: r.order_id,
            line_no: r.line_no,
            product_id: r.product_id,
            product_name: r.product_name,
            unit_price: r.unit_price,
            quantity: r.quantity,
            line_total: r.line_total,
        }
    }
}

#[derive(DeserializeRow)]
struct HistoryRow {
    #[allow(dead_code)] // cột partition key: cần có để ánh xạ theo tên cột
    order_id: Uuid,
    event_id: CqlTimeuuid,
    old_status: Option<String>,
    new_status: String,
    changed_by: Option<String>,
    note: Option<String>,
}

impl TryFrom<HistoryRow> for HistoryEvent {
    type Error = AppError;

    fn try_from(r: HistoryRow) -> AppResult<Self> {
        let event_id: Uuid = r.event_id.into();
        Ok(HistoryEvent {
            event_id,
            changed_at: timeuuid_to_datetime(event_id),
            old_status: parse_db_opt(r.old_status)?,
            new_status: parse_db(&r.new_status)?,
            changed_by: r.changed_by,
            note: r.note,
        })
    }
}

/// Đổi kết quả LWT của hạ tầng thành `CasResult` của tầng repository.
impl From<LwtOutcome> for CasResult {
    fn from(o: LwtOutcome) -> Self {
        if o.applied {
            CasResult::Applied
        } else {
            CasResult::Rejected {
                current: o.current_text(0),
            }
        }
    }
}

// ======================================================================= Repository

pub struct CassandraOrderRepository {
    db: Database,
    // đọc
    select_order: PreparedStatement,
    select_items: PreparedStatement,
    select_history: PreparedStatement,
    select_by_customer: PreparedStatement,
    select_by_customer_status: PreparedStatement,
    select_first_of_customer: PreparedStatement,
    select_by_status_day: PreparedStatement,
    count_status_day: PreparedStatement,
    // ghi
    insert_order: PreparedStatement,
    insert_customer_order: PreparedStatement,
    insert_status_day: PreparedStatement,
    insert_item: PreparedStatement,
    insert_history: PreparedStatement,
    update_customer_order_status: PreparedStatement,
    update_customer_order_payment: PreparedStatement,
    delete_status_day: PreparedStatement,
    delete_customer_order: PreparedStatement,
    delete_items: PreparedStatement,
    delete_history: PreparedStatement,
    // compare-and-set (LWT) trên bản gốc
    cas_status: PreparedStatement,
    cas_details: PreparedStatement,
    cas_delete: PreparedStatement,
}

impl CassandraOrderRepository {
    pub async fn new(db: Database) -> AppResult<Self> {
        Ok(Self {
            select_order: db.prepare(&format!("SELECT {ORDER_COLS} FROM orders_by_id WHERE order_id = ?")).await?,
            select_items: db.prepare(&format!("SELECT {ITEM_COLS} FROM order_items_by_order WHERE order_id = ?")).await?,
            select_history: db
                .prepare(&format!("SELECT {HISTORY_COLS} FROM order_history_by_order WHERE order_id = ?"))
                .await?,
            // range query trên clustering column order_date, trong 1 partition customer_id
            select_by_customer: db
                .prepare(&format!(
                    "SELECT {CUSTOMER_ORDER_COLS} FROM orders_by_customer \
                     WHERE customer_id = ? AND order_date >= ? AND order_date < ?"
                ))
                .await?,
            // lọc cột thường nhưng vẫn trong 1 partition => ALLOW FILTERING có chi phí bị chặn
            select_by_customer_status: db
                .prepare(&format!(
                    "SELECT {CUSTOMER_ORDER_COLS} FROM orders_by_customer \
                     WHERE customer_id = ? AND order_date >= ? AND order_date < ? AND status = ? ALLOW FILTERING"
                ))
                .await?,
            select_first_of_customer: db
                .prepare("SELECT order_id FROM orders_by_customer WHERE customer_id = ? LIMIT 1")
                .await?,
            select_by_status_day: db
                .prepare(&format!(
                    "SELECT {STATUS_DAY_COLS} FROM orders_by_status_day WHERE status = ? AND order_day = ? LIMIT ?"
                ))
                .await?,
            count_status_day: db
                .prepare("SELECT COUNT(*), SUM(total_amount) FROM orders_by_status_day WHERE status = ? AND order_day = ?")
                .await?,
            insert_order: db
                .prepare(&format!("INSERT INTO orders_by_id ({ORDER_COLS}) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"))
                .await?,
            insert_customer_order: db
                .prepare(&format!("INSERT INTO orders_by_customer ({CUSTOMER_ORDER_COLS}) VALUES (?, ?, ?, ?, ?, ?, ?)"))
                .await?,
            insert_status_day: db
                .prepare(&format!("INSERT INTO orders_by_status_day ({STATUS_DAY_COLS}) VALUES (?, ?, ?, ?, ?, ?, ?)"))
                .await?,
            insert_item: db
                .prepare(&format!("INSERT INTO order_items_by_order ({ITEM_COLS}) VALUES (?, ?, ?, ?, ?, ?, ?)"))
                .await?,
            insert_history: db
                .prepare(&format!("INSERT INTO order_history_by_order ({HISTORY_COLS}) VALUES (?, ?, ?, ?, ?, ?)"))
                .await?,
            update_customer_order_status: db
                .prepare("UPDATE orders_by_customer SET status = ? WHERE customer_id = ? AND order_date = ? AND order_id = ?")
                .await?,
            update_customer_order_payment: db
                .prepare(
                    "UPDATE orders_by_customer SET payment_method = ? WHERE customer_id = ? AND order_date = ? AND order_id = ?",
                )
                .await?,
            delete_status_day: db
                .prepare(
                    "DELETE FROM orders_by_status_day WHERE status = ? AND order_day = ? AND order_date = ? AND order_id = ?",
                )
                .await?,
            delete_customer_order: db
                .prepare("DELETE FROM orders_by_customer WHERE customer_id = ? AND order_date = ? AND order_id = ?")
                .await?,
            delete_items: db.prepare("DELETE FROM order_items_by_order WHERE order_id = ?").await?,
            delete_history: db.prepare("DELETE FROM order_history_by_order WHERE order_id = ?").await?,
            cas_status: db
                .prepare_lwt("UPDATE orders_by_id SET status = ?, updated_at = ? WHERE order_id = ? IF status = ?")
                .await?,
            cas_details: db
                .prepare_lwt(
                    "UPDATE orders_by_id SET shipping_address = ?, note = ?, payment_method = ?, updated_at = ? \
                     WHERE order_id = ? IF status = ?",
                )
                .await?,
            cas_delete: db.prepare_lwt("DELETE FROM orders_by_id WHERE order_id = ? IF status = ?").await?,
            db,
        })
    }

    // ---------------------------------------------------------- các mảnh batch dùng lại nhiều nơi

    fn add_status_day_row(&self, b: &mut BatchBuilder, o: &Order) {
        b.add(
            &self.insert_status_day,
            (
                o.status.as_str(),
                order_day(o.order_date),
                o.order_date,
                o.order_id,
                o.customer_id,
                o.customer_name.clone(),
                o.total_amount,
            ),
        );
    }

    fn remove_status_day_row(&self, b: &mut BatchBuilder, o: &Order, status: OrderStatus) {
        b.add(
            &self.delete_status_day,
            (
                status.as_str(),
                order_day(o.order_date),
                o.order_date,
                o.order_id,
            ),
        );
    }

    fn add_history_row(&self, b: &mut BatchBuilder, order_id: Uuid, e: &StatusEvent) {
        b.add(
            &self.insert_history,
            (
                order_id,
                CqlTimeuuid::from(e.event_id),
                e.old_status.map(|s| s.as_str()),
                e.new_status.as_str(),
                e.changed_by.clone(),
                e.note.clone(),
            ),
        );
    }

    fn set_customer_order_status(&self, b: &mut BatchBuilder, o: &Order) {
        b.add(
            &self.update_customer_order_status,
            (o.status.as_str(), o.customer_id, o.order_date, o.order_id),
        );
    }

    fn set_customer_order_payment(&self, b: &mut BatchBuilder, o: &Order) {
        let payment = o.payment_method.map(|p| p.as_str());
        b.add(
            &self.update_customer_order_payment,
            (payment, o.customer_id, o.order_date, o.order_id),
        );
    }
}

#[async_trait]
impl OrderRepository for CassandraOrderRepository {
    async fn find(&self, order_id: Uuid) -> AppResult<Option<Order>> {
        let row = self
            .db
            .session()
            .execute_unpaged(&self.select_order, (order_id,))
            .await?
            .into_rows_result()?
            .maybe_first_row::<OrderRow>()?;
        row.map(Order::try_from).transpose()
    }

    async fn items(&self, order_id: Uuid) -> AppResult<Vec<OrderItem>> {
        let rows = self
            .db
            .session()
            .execute_unpaged(&self.select_items, (order_id,))
            .await?
            .into_rows_result()?;
        let items = rows
            .rows::<ItemRow>()?
            .map(|r| r.map(OrderItem::from))
            .collect::<Result<_, _>>()?;
        Ok(items)
    }

    async fn history(&self, order_id: Uuid) -> AppResult<Vec<HistoryEvent>> {
        let rows = self
            .db
            .session()
            .execute_unpaged(&self.select_history, (order_id,))
            .await?
            .into_rows_result()?;
        rows.rows::<HistoryRow>()?
            .map(|r| HistoryEvent::try_from(r?))
            .collect()
    }

    async fn list_by_customer(&self, q: &CustomerOrdersQuery) -> AppResult<Page<CustomerOrder>> {
        let paging_state = paging::decode_token(q.page_token.as_deref())?;
        let session = self.db.session();
        let (result, paging_resp) = match q.status {
            None => {
                let mut stmt = self.select_by_customer.clone();
                stmt.set_page_size(q.page_size);
                session
                    .execute_single_page(&stmt, (q.customer_id, q.from, q.to), paging_state)
                    .await?
            }
            Some(status) => {
                let mut stmt = self.select_by_customer_status.clone();
                stmt.set_page_size(q.page_size);
                let values = (q.customer_id, q.from, q.to, status.as_str());
                session
                    .execute_single_page(&stmt, values, paging_state)
                    .await?
            }
        };
        let items = result
            .into_rows_result()?
            .rows::<CustomerOrderRow>()?
            .map(|r| CustomerOrder::try_from(r?))
            .collect::<AppResult<Vec<_>>>()?;
        Ok(Page {
            items,
            next_page_token: paging::next_token(paging_resp),
        })
    }

    async fn customer_has_orders(&self, customer_id: Uuid) -> AppResult<bool> {
        let rows = self
            .db
            .session()
            .execute_unpaged(&self.select_first_of_customer, (customer_id,))
            .await?
            .into_rows_result()?;
        Ok(rows.rows_num() > 0)
    }

    async fn list_by_status_day(
        &self,
        status: OrderStatus,
        day: NaiveDate,
        limit: i32,
    ) -> AppResult<Vec<StatusDayOrder>> {
        let rows = self
            .db
            .session()
            .execute_unpaged(&self.select_by_status_day, (status.as_str(), day, limit))
            .await?
            .into_rows_result()?;
        rows.rows::<StatusDayRow>()?
            .map(|r| StatusDayOrder::try_from(r?))
            .collect()
    }

    async fn count_by_status_day(
        &self,
        status: OrderStatus,
        day: NaiveDate,
    ) -> AppResult<(i64, i64)> {
        let row = self
            .db
            .session()
            .execute_unpaged(&self.count_status_day, (status.as_str(), day))
            .await?
            .into_rows_result()?
            .maybe_first_row::<(i64, Option<i64>)>()?;
        Ok(row
            .map(|(count, sum)| (count, sum.unwrap_or(0)))
            .unwrap_or((0, 0)))
    }

    async fn create(
        &self,
        o: &Order,
        items: &[OrderItem],
        first_event: &StatusEvent,
    ) -> AppResult<()> {
        let payment = o.payment_method.map(|p| p.as_str());
        let mut b = self.db.logged_batch();
        b.add(
            &self.insert_order,
            (
                o.order_id,
                o.customer_id,
                o.customer_name.clone(),
                o.order_date,
                o.status.as_str(),
                o.total_amount,
                o.item_count,
                payment,
                o.shipping_address.clone(),
                o.note.clone(),
                o.updated_at,
            ),
        );
        b.add(
            &self.insert_customer_order,
            (
                o.customer_id,
                o.order_date,
                o.order_id,
                o.status.as_str(),
                o.total_amount,
                o.item_count,
                payment,
            ),
        );
        self.add_status_day_row(&mut b, o);
        for it in items {
            b.add(
                &self.insert_item,
                (
                    it.order_id,
                    it.line_no,
                    it.product_id.clone(),
                    it.product_name.clone(),
                    it.unit_price,
                    it.quantity,
                    it.line_total,
                ),
            );
        }
        self.add_history_row(&mut b, o.order_id, first_event);
        self.db.execute_batch(b).await
    }

    async fn compare_and_set_status(
        &self,
        order_id: Uuid,
        expected: OrderStatus,
        new_status: OrderStatus,
        at: DateTime<Utc>,
    ) -> AppResult<CasResult> {
        let values = (new_status.as_str(), at, order_id, expected.as_str());
        Ok(self.db.execute_lwt(&self.cas_status, values).await?.into())
    }

    async fn sync_status_replicas(
        &self,
        o: &Order,
        old_status: OrderStatus,
        event: &StatusEvent,
    ) -> AppResult<()> {
        let mut b = self.db.logged_batch();
        self.set_customer_order_status(&mut b, o);
        // Lưu ý: chỉ DELETE khi trạng thái cũ khác trạng thái mới. Nếu DELETE và INSERT
        // cùng MỘT dòng trong cùng batch (chung timestamp) thì tombstone sẽ thắng.
        if old_status != o.status {
            self.remove_status_day_row(&mut b, o, old_status);
        }
        self.add_status_day_row(&mut b, o);
        self.add_history_row(&mut b, o.order_id, event);
        self.db.execute_batch(b).await
    }

    async fn compare_and_set_details(
        &self,
        o: &Order,
        expected: OrderStatus,
    ) -> AppResult<CasResult> {
        let payment = o.payment_method.map(|p| p.as_str());
        let values = (
            &o.shipping_address,
            &o.note,
            payment,
            o.updated_at,
            o.order_id,
            expected.as_str(),
        );
        Ok(self.db.execute_lwt(&self.cas_details, values).await?.into())
    }

    async fn sync_payment_replica(&self, o: &Order) -> AppResult<()> {
        let mut b = self.db.logged_batch();
        self.set_customer_order_payment(&mut b, o);
        self.db.execute_batch(b).await
    }

    async fn compare_and_delete(
        &self,
        order_id: Uuid,
        expected: OrderStatus,
    ) -> AppResult<CasResult> {
        Ok(self
            .db
            .execute_lwt(&self.cas_delete, (order_id, expected.as_str()))
            .await?
            .into())
    }

    async fn delete_replicas(&self, o: &Order) -> AppResult<()> {
        let mut b = self.db.logged_batch();
        b.add(
            &self.delete_customer_order,
            (o.customer_id, o.order_date, o.order_id),
        );
        self.remove_status_day_row(&mut b, o, o.status);
        b.add(&self.delete_items, (o.order_id,));
        b.add(&self.delete_history, (o.order_id,));
        self.db.execute_batch(b).await
    }

    async fn rebuild_replicas(&self, o: &Order) -> AppResult<usize> {
        let mut b = self.db.logged_batch();
        self.set_customer_order_status(&mut b, o);
        self.set_customer_order_payment(&mut b, o);
        for stale in OrderStatus::ALL.iter().filter(|s| **s != o.status) {
            self.remove_status_day_row(&mut b, o, *stale);
        }
        self.add_status_day_row(&mut b, o);
        let statements = b.len();
        self.db.execute_batch(b).await?;
        Ok(statements)
    }
}
