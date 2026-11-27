//! Nghiệp vụ đơn hàng — nơi xử lý bài toán "một nghiệp vụ, nhiều bảng".
//!
//! | Nghiệp vụ       | Cơ chế                                                                   |
//! |-----------------|--------------------------------------------------------------------------|
//! | Tạo đơn         | 1 logged batch ghi 5 bảng (atomic, không isolation giữa partition)        |
//! | Đổi trạng thái  | Pha 1: compare-and-set (LWT) trên bản gốc -> chặn cập nhật đồng thời      |
//! |                 | Pha 2: logged batch đồng bộ bản sao + lịch sử, có RetryPolicy (idempotent)|
//! | Sửa thông tin   | compare-and-set + đồng bộ bản sao payment_method                          |
//! | Xóa đơn         | Pha 1: compare-and-delete bản gốc; Pha 2: batch xóa bản sao               |
//! | Đồng bộ lại     | dựng lại bản sao từ bản gốc (orders_by_id = nguồn sự thật)                |

use chrono::{Duration, NaiveDate, Utc};
use futures::stream::{self, StreamExt, TryStreamExt};
use uuid::Uuid;

use crate::domain::order::{
    price_lines, ChangeStatusInput, CreateOrderInput, CustomerOrder, DailyStats, HistoryEvent,
    Order, OrderDetail, StatusCount, StatusDayOrder, StatusEvent, UpdateOrderInput,
};
use crate::domain::order_status::OrderStatus;
use crate::domain::validation;
use crate::error::{AppError, AppResult};
use crate::repositories::{
    CasResult, CustomerOrdersQuery, DynCustomerRepository, DynOrderRepository,
};
use crate::services::retry::RetryPolicy;
use crate::util::paging::{page_size, Page};
use crate::util::time::{day_start_utc, days_inclusive, new_timeuuid, now_ms, order_day};

pub const MAX_DAYS_WITH_STATUS: i64 = 31;
pub const MAX_DAYS_ALL_STATUSES: i64 = 7;
pub const SEARCH_LIMIT: i32 = 500;
/// Số truy vấn partition chạy đồng thời tối đa (tránh dồn tải lên coordinator).
const PARALLEL_QUERIES: usize = 16;

/// Bộ lọc danh sách đơn của một khách hàng (dữ liệu từ query string).
#[derive(Debug, Default, Clone)]
pub struct CustomerOrderFilter {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub status: Option<OrderStatus>,
    pub page_size: Option<i32>,
    pub page_token: Option<String>,
}

pub struct OrderService {
    orders: DynOrderRepository,
    customers: DynCustomerRepository,
    retry: RetryPolicy,
}

impl OrderService {
    pub fn new(
        orders: DynOrderRepository,
        customers: DynCustomerRepository,
        retry: RetryPolicy,
    ) -> Self {
        Self {
            orders,
            customers,
            retry,
        }
    }

    async fn get_order(&self, id: Uuid) -> AppResult<Order> {
        self.orders
            .find(id)
            .await?
            .ok_or_else(|| AppError::not_found(format!("Không tìm thấy đơn hàng {id}")))
    }

    // =================================================================== ĐỌC

    pub async fn detail(&self, id: Uuid) -> AppResult<OrderDetail> {
        // 3 truy vấn độc lập trên 3 bảng -> chạy song song, mỗi truy vấn đọc đúng 1 partition
        let (order, items, history) = tokio::try_join!(
            self.get_order(id),
            self.orders.items(id),
            self.orders.history(id)
        )?;
        Ok(OrderDetail {
            allowed_next_statuses: order.status.allowed_next().to_vec(),
            order,
            items,
            history,
        })
    }

    pub async fn history(&self, id: Uuid) -> AppResult<Vec<HistoryEvent>> {
        let events = self.orders.history(id).await?;
        if events.is_empty() {
            self.get_order(id).await?; // phân biệt "đơn không tồn tại" với "chưa có sự kiện"
        }
        Ok(events)
    }

    pub async fn list_by_customer(
        &self,
        customer_id: Uuid,
        filter: CustomerOrderFilter,
    ) -> AppResult<Page<CustomerOrder>> {
        if self.customers.find_by_id(customer_id).await?.is_none() {
            return Err(AppError::not_found(format!(
                "Không tìm thấy khách hàng {customer_id}"
            )));
        }
        let from = day_start_utc(filter.from.unwrap_or_else(earliest_day));
        let to = filter
            .to
            .map(|d| day_start_utc(d + Duration::days(1)))
            .unwrap_or_else(|| Utc::now() + Duration::days(1));
        if to <= from {
            return Err(AppError::validation("Ngày kết thúc phải sau ngày bắt đầu"));
        }
        let query = CustomerOrdersQuery {
            customer_id,
            from,
            to,
            status: filter.status,
            page_size: page_size(filter.page_size),
            page_token: filter.page_token,
        };
        self.orders.list_by_customer(&query).await
    }

    /// Tìm đơn theo trạng thái + khoảng ngày: đọc song song các partition (status, day) rồi hợp nhất.
    pub async fn search_by_status(
        &self,
        status: Option<OrderStatus>,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<StatusDayOrder>> {
        let days = validate_day_range(from, to, status.is_some())?;
        let statuses: Vec<OrderStatus> =
            status.map_or_else(|| OrderStatus::ALL.to_vec(), |s| vec![s]);
        // Gom sẵn danh sách partition vào Vec (tránh iterator lồng nhau bị giữ qua `.await`).
        let partitions: Vec<(OrderStatus, NaiveDate)> = statuses
            .iter()
            .flat_map(|&s| days.iter().map(move |&d| (s, d)))
            .collect();

        let mut rows: Vec<StatusDayOrder> = stream::iter(partitions)
            .map(|(s, d)| self.orders.list_by_status_day(s, d, SEARCH_LIMIT))
            .buffer_unordered(PARALLEL_QUERIES)
            .try_concat()
            .await?;
        rows.sort_by_key(|r| std::cmp::Reverse(r.order_date));
        rows.truncate(SEARCH_LIMIT as usize);
        Ok(rows)
    }

    /// Thống kê N ngày × 7 trạng thái; COUNT/SUM chạy trên từng partition (status, day).
    pub async fn dashboard(
        &self,
        end_day: Option<NaiveDate>,
        days: Option<i64>,
    ) -> AppResult<Vec<DailyStats>> {
        let end = end_day.unwrap_or_else(|| order_day(Utc::now()));
        let span = days.unwrap_or(7).clamp(1, 31);
        let all_days = days_inclusive(end - Duration::days(span - 1), end);
        let partitions: Vec<(NaiveDate, OrderStatus)> = all_days
            .iter()
            .flat_map(|&d| OrderStatus::ALL.iter().map(move |&s| (d, s)))
            .collect();

        let counts: Vec<(NaiveDate, StatusCount)> = stream::iter(partitions)
            .map(|(d, s)| async move {
                let (order_count, revenue) = self.orders.count_by_status_day(s, d).await?;
                Ok::<_, AppError>((
                    d,
                    StatusCount {
                        status: s,
                        order_count,
                        revenue,
                    },
                ))
            })
            .buffered(PARALLEL_QUERIES) // giữ nguyên thứ tự => gom theo ngày dễ dàng
            .try_collect()
            .await?;

        Ok(all_days
            .into_iter()
            .map(|day| {
                let by_status: Vec<StatusCount> = counts
                    .iter()
                    .filter(|(d, _)| *d == day)
                    .map(|(_, c)| c.clone())
                    .collect();
                DailyStats {
                    day,
                    total_orders: by_status.iter().map(|c| c.order_count).sum(),
                    total_revenue: by_status
                        .iter()
                        .filter(|c| c.status.counts_as_revenue())
                        .map(|c| c.revenue)
                        .sum(),
                    by_status,
                }
            })
            .collect())
    }

    // =================================================================== GHI

    pub async fn create(&self, input: &CreateOrderInput, actor: &str) -> AppResult<OrderDetail> {
        let customer = self
            .customers
            .find_by_id(input.customer_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found(format!("Không tìm thấy khách hàng {}", input.customer_id))
            })?;
        let order_id = Uuid::new_v4();
        let priced = price_lines(order_id, &input.items)?;
        let shipping_address =
            validation::optional_text(input.shipping_address.as_deref(), "Địa chỉ giao hàng", 250)?
                .or_else(|| customer.default_shipping_address());
        let now = now_ms();
        let order = Order {
            order_id,
            customer_id: customer.customer_id,
            customer_name: Some(customer.full_name.clone()),
            order_date: now,
            status: OrderStatus::Pending,
            total_amount: priced.total_amount,
            item_count: priced.item_count,
            payment_method: Some(input.payment_method),
            shipping_address,
            note: validation::optional_text(input.note.as_deref(), "Ghi chú", 500)?,
            updated_at: Some(now),
        };
        let first_event = StatusEvent {
            event_id: new_timeuuid(),
            old_status: None,
            new_status: OrderStatus::Pending,
            changed_by: actor.to_string(),
            note: Some("Tạo đơn hàng".into()),
        };
        self.orders
            .create(&order, &priced.items, &first_event)
            .await?;
        self.detail(order_id).await
    }

    pub async fn update(&self, id: Uuid, input: &UpdateOrderInput) -> AppResult<OrderDetail> {
        let current = self.get_order(id).await?;
        if !current.status.is_editable() {
            return Err(AppError::conflict(format!(
                "Đơn đang ở trạng thái {} — chỉ sửa được khi PENDING hoặc CONFIRMED",
                current.status
            )));
        }
        let mut changed = current.clone();
        if let Some(address) = input.shipping_address.as_deref() {
            changed.shipping_address =
                validation::optional_text(Some(address), "Địa chỉ giao hàng", 250)?;
        }
        if let Some(note) = input.note.as_deref() {
            changed.note = validation::optional_text(Some(note), "Ghi chú", 500)?;
        }
        if let Some(payment) = input.payment_method {
            changed.payment_method = Some(payment);
        }
        changed.updated_at = Some(now_ms());

        if let CasResult::Rejected {
            current: now_status,
        } = self
            .orders
            .compare_and_set_details(&changed, current.status)
            .await?
        {
            return Err(AppError::conflict(format!(
                "Đơn vừa được người khác chuyển sang {} — hãy tải lại",
                now_status.unwrap_or_default()
            )));
        }
        if changed.payment_method != current.payment_method {
            self.retry
                .run(|| self.orders.sync_payment_replica(&changed))
                .await?;
        }
        self.detail(id).await
    }

    pub async fn change_status(
        &self,
        id: Uuid,
        input: &ChangeStatusInput,
        actor: &str,
    ) -> AppResult<OrderDetail> {
        let target = input.new_status;
        let note = validation::optional_text(input.note.as_deref(), "Ghi chú", 500)?;
        let mut order = self.get_order(id).await?;
        let current = order.status;
        ensure_transition(current, target)?;

        // ---- Pha 1: compare-and-set trên bản gốc
        let now = now_ms();
        if let CasResult::Rejected { current: actual } = self
            .orders
            .compare_and_set_status(id, current, target, now)
            .await?
        {
            return Err(AppError::conflict(format!(
                "Đơn đã được cập nhật đồng thời sang {} — thao tác của bạn không được áp dụng",
                actual.unwrap_or_else(|| "trạng thái khác".into())
            )));
        }
        order.status = target;
        order.updated_at = Some(now);

        // ---- Pha 2: đồng bộ bản sao + lịch sử (event_id cố định => retry an toàn)
        let event = StatusEvent {
            event_id: new_timeuuid(),
            old_status: Some(current),
            new_status: target,
            changed_by: actor.to_string(),
            note,
        };
        if let Err(e) = self
            .retry
            .run(|| self.orders.sync_status_replicas(&order, current, &event))
            .await
        {
            tracing::error!(order_id = %id, error = %e, "đã đổi trạng thái gốc nhưng chưa đồng bộ bản sao");
            return Err(AppError::internal(format!(
                "Đã đổi trạng thái gốc nhưng chưa đồng bộ được bảng phụ ({e}). \
                 Dùng chức năng 'Đồng bộ lại' tại trang Quản trị."
            )));
        }
        self.detail(id).await
    }

    pub async fn delete(&self, id: Uuid) -> AppResult<()> {
        let order = self.get_order(id).await?;
        if !order.status.is_deletable() {
            return Err(AppError::conflict(format!(
                "Chỉ xóa được đơn PENDING hoặc CANCELLED (đơn đang {}) — lịch sử giao dịch thật phải được giữ lại",
                order.status
            )));
        }
        if !self
            .orders
            .compare_and_delete(id, order.status)
            .await?
            .is_applied()
        {
            return Err(AppError::conflict(
                "Đơn vừa bị thay đổi trạng thái — không xóa",
            ));
        }
        self.retry.run(|| self.orders.delete_replicas(&order)).await
    }

    /// Dựng lại bản sao từ bản gốc. Trả về số câu lệnh đã chạy trong batch.
    pub async fn resync(&self, id: Uuid) -> AppResult<usize> {
        let order = self.get_order(id).await?;
        self.orders.rebuild_replicas(&order).await
    }
}

/// Mốc bắt đầu mặc định khi client không chọn "từ ngày".
fn earliest_day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2000, 1, 1).expect("ngày hợp lệ")
}

/// Kiểm tra chuyển trạng thái theo máy trạng thái.
fn ensure_transition(current: OrderStatus, target: OrderStatus) -> AppResult<()> {
    if current.can_transition_to(target) {
        return Ok(());
    }
    let allowed: Vec<&str> = current
        .allowed_next()
        .iter()
        .map(OrderStatus::as_str)
        .collect();
    let hint = if allowed.is_empty() {
        "(không có — trạng thái kết thúc)".to_string()
    } else {
        allowed.join(", ")
    };
    Err(AppError::conflict(format!(
        "Không thể chuyển {current} → {target}. Trạng thái hợp lệ tiếp theo: {hint}"
    )))
}

/// Giới hạn khoảng ngày tìm kiếm = giới hạn số partition phải đọc.
pub fn validate_day_range(
    from: NaiveDate,
    to: NaiveDate,
    has_status: bool,
) -> AppResult<Vec<NaiveDate>> {
    if to < from {
        return Err(AppError::validation("Ngày kết thúc phải sau ngày bắt đầu"));
    }
    let max = if has_status {
        MAX_DAYS_WITH_STATUS
    } else {
        MAX_DAYS_ALL_STATUSES
    };
    if (to - from).num_days() + 1 > max {
        let scope = if has_status {
            "khi chọn trạng thái"
        } else {
            "khi không chọn trạng thái"
        };
        return Err(AppError::validation(format!(
            "Khoảng tìm kiếm tối đa {max} ngày {scope} (mỗi ngày × trạng thái là 1 partition phải đọc)"
        )));
    }
    Ok(days_inclusive(from, to))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::domain::customer::Customer;
    use crate::domain::order::{OrderItemInput, PaymentMethod};
    use crate::services::fakes::{InMemoryCustomerRepository, InMemoryOrderRepository};

    struct Fixture {
        svc: OrderService,
        orders: Arc<InMemoryOrderRepository>,
        customer_id: Uuid,
    }

    async fn fixture() -> Fixture {
        let customers = Arc::new(InMemoryCustomerRepository::default());
        let orders = Arc::new(InMemoryOrderRepository::default());
        let customer_id = Uuid::new_v4();
        customers.insert(Customer {
            customer_id,
            full_name: "Lý Gia Mai".into(),
            email: "mai@example.vn".into(),
            phone: None,
            address: Some("1 Lê Lợi".into()),
            city: Some("TP. Hồ Chí Minh".into()),
            created_at: None,
            updated_at: None,
        });
        let svc = OrderService::new(orders.clone(), customers, RetryPolicy::immediate(3));
        Fixture {
            svc,
            orders,
            customer_id,
        }
    }

    fn new_order(customer_id: Uuid) -> CreateOrderInput {
        CreateOrderInput {
            customer_id,
            payment_method: PaymentMethod::Cod,
            shipping_address: None,
            note: None,
            items: vec![OrderItemInput {
                product_id: "SKU-ACC-001".into(),
                quantity: 2,
            }],
        }
    }

    fn to(status: OrderStatus) -> ChangeStatusInput {
        ChangeStatusInput {
            new_status: status,
            note: None,
        }
    }

    #[tokio::test]
    async fn create_prices_order_and_records_first_event() {
        let f = fixture().await;
        let d = f
            .svc
            .create(&new_order(f.customer_id), "admin")
            .await
            .unwrap();
        assert_eq!(d.order.status, OrderStatus::Pending);
        assert_eq!(d.order.total_amount, 2 * 1_290_000);
        assert_eq!(
            d.order.shipping_address.as_deref(),
            Some("1 Lê Lợi, TP. Hồ Chí Minh")
        );
        assert_eq!(d.history.len(), 1);
        assert_eq!(
            d.allowed_next_statuses,
            vec![OrderStatus::Confirmed, OrderStatus::Cancelled]
        );
    }

    #[tokio::test]
    async fn status_change_follows_state_machine() {
        let f = fixture().await;
        let id = f
            .svc
            .create(&new_order(f.customer_id), "admin")
            .await
            .unwrap()
            .order
            .order_id;
        assert!(matches!(
            f.svc
                .change_status(id, &to(OrderStatus::Delivered), "a")
                .await,
            Err(AppError::Conflict(_))
        ));
        let d = f
            .svc
            .change_status(id, &to(OrderStatus::Confirmed), "a")
            .await
            .unwrap();
        assert_eq!(d.order.status, OrderStatus::Confirmed);
        assert_eq!(d.history.len(), 2);
    }

    #[tokio::test]
    async fn concurrent_change_is_rejected_by_compare_and_set() {
        let f = fixture().await;
        let id = f
            .svc
            .create(&new_order(f.customer_id), "admin")
            .await
            .unwrap()
            .order
            .order_id;
        f.orders.reject_next_cas("CANCELLED"); // giả lập: người khác vừa hủy đơn
        let err = f
            .svc
            .change_status(id, &to(OrderStatus::Confirmed), "a")
            .await
            .unwrap_err();
        assert!(matches!(err, AppError::Conflict(ref m) if m.contains("CANCELLED")));
        assert_eq!(
            f.orders.sync_calls(),
            0,
            "pha 2 không được chạy khi pha 1 thất bại"
        );
    }

    #[tokio::test]
    async fn replica_sync_is_retried() {
        let f = fixture().await;
        let id = f
            .svc
            .create(&new_order(f.customer_id), "admin")
            .await
            .unwrap()
            .order
            .order_id;
        f.orders.fail_next_syncs(2);
        assert!(f
            .svc
            .change_status(id, &to(OrderStatus::Confirmed), "a")
            .await
            .is_ok());
        assert_eq!(f.orders.sync_calls(), 3);

        f.orders.fail_next_syncs(3);
        let err = f
            .svc
            .change_status(id, &to(OrderStatus::Processing), "a")
            .await
            .unwrap_err();
        assert!(matches!(err, AppError::Internal(ref m) if m.contains("Đồng bộ lại")));
    }

    #[tokio::test]
    async fn only_pending_or_cancelled_orders_can_be_deleted() {
        let f = fixture().await;
        let id = f
            .svc
            .create(&new_order(f.customer_id), "admin")
            .await
            .unwrap()
            .order
            .order_id;
        f.svc
            .change_status(id, &to(OrderStatus::Confirmed), "a")
            .await
            .unwrap();
        assert!(matches!(f.svc.delete(id).await, Err(AppError::Conflict(_))));
        f.svc
            .change_status(id, &to(OrderStatus::Cancelled), "a")
            .await
            .unwrap();
        f.svc.delete(id).await.unwrap();
        assert!(matches!(f.svc.detail(id).await, Err(AppError::NotFound(_))));
    }

    #[test]
    fn day_range_limits_partitions() {
        let d = |m, day| NaiveDate::from_ymd_opt(2026, m, day).unwrap();
        assert_eq!(
            validate_day_range(d(11, 1), d(11, 30), true).unwrap().len(),
            30
        );
        assert!(validate_day_range(d(11, 1), d(12, 5), true).is_err());
        assert_eq!(
            validate_day_range(d(11, 1), d(11, 7), false).unwrap().len(),
            7
        );
        assert!(validate_day_range(d(11, 1), d(11, 8), false).is_err());
        assert!(validate_day_range(d(11, 5), d(11, 1), true).is_err());
    }
}
