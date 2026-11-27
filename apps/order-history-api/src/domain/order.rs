//! Đơn hàng, dòng sản phẩm, lịch sử trạng thái và thống kê.

use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::catalog;
use super::order_status::OrderStatus;
use crate::error::{AppError, AppResult};

pub const MAX_ITEMS_PER_ORDER: usize = 20;
pub const MAX_QTY_PER_LINE: i32 = 99;

string_enum! {
    /// Phương thức thanh toán.
    pub enum PaymentMethod ("Phương thức thanh toán") {
        Cod => "COD",
        BankTransfer => "BANK_TRANSFER",
        EWallet => "E_WALLET",
        CreditCard => "CREDIT_CARD",
    }
}

/// Đơn hàng (bản ghi gốc — "nguồn sự thật" — trong `orders_by_id`).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Order {
    pub order_id: Uuid,
    pub customer_id: Uuid,
    /// Tên khách tại thời điểm đặt (ảnh chụp, như trên hóa đơn)
    pub customer_name: Option<String>,
    pub order_date: DateTime<Utc>,
    pub status: OrderStatus,
    /// Tổng tiền VND
    pub total_amount: i64,
    pub item_count: i32,
    pub payment_method: Option<PaymentMethod>,
    pub shipping_address: Option<String>,
    pub note: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Một dòng sản phẩm của đơn.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct OrderItem {
    pub order_id: Uuid,
    pub line_no: i32,
    pub product_id: String,
    pub product_name: String,
    pub unit_price: i64,
    pub quantity: i32,
    pub line_total: i64,
}

/// Tóm tắt đơn trong danh sách đơn của một khách hàng (`orders_by_customer`).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct CustomerOrder {
    pub customer_id: Uuid,
    pub order_date: DateTime<Utc>,
    pub order_id: Uuid,
    pub status: OrderStatus,
    pub total_amount: i64,
    pub item_count: i32,
    pub payment_method: Option<PaymentMethod>,
}

/// Tóm tắt đơn khi tìm theo trạng thái + ngày (`orders_by_status_day`).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct StatusDayOrder {
    pub status: OrderStatus,
    pub order_day: NaiveDate,
    pub order_date: DateTime<Utc>,
    pub order_id: Uuid,
    pub customer_id: Uuid,
    pub customer_name: Option<String>,
    pub total_amount: i64,
}

/// Một sự kiện đổi trạng thái (`order_history_by_order`).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct HistoryEvent {
    /// timeuuid — vừa duy nhất vừa mang thời điểm
    pub event_id: Uuid,
    pub changed_at: Option<DateTime<Utc>>,
    pub old_status: Option<OrderStatus>,
    pub new_status: OrderStatus,
    pub changed_by: Option<String>,
    pub note: Option<String>,
}

/// Một sự kiện trạng thái CHUẨN BỊ ghi. `event_id` được sinh trước khi ghi nên
/// ghi lại nhiều lần (retry) vẫn là cùng một dòng => idempotent.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusEvent {
    pub event_id: Uuid,
    pub old_status: Option<OrderStatus>,
    pub new_status: OrderStatus,
    pub changed_by: String,
    pub note: Option<String>,
}

/// Chi tiết đầy đủ của một đơn.
#[derive(Debug, Serialize, ToSchema)]
pub struct OrderDetail {
    pub order: Order,
    pub items: Vec<OrderItem>,
    pub history: Vec<HistoryEvent>,
    /// Trạng thái hợp lệ tiếp theo (frontend dùng để hiện nút thao tác)
    pub allowed_next_statuses: Vec<OrderStatus>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct StatusCount {
    pub status: OrderStatus,
    pub order_count: i64,
    pub revenue: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DailyStats {
    pub day: NaiveDate,
    pub by_status: Vec<StatusCount>,
    pub total_orders: i64,
    /// Không tính đơn CANCELLED / RETURNED
    pub total_revenue: i64,
}

// ------------------------------------------------------------------ dữ liệu đầu vào

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct OrderItemInput {
    #[schema(example = "SKU-ACC-001")]
    pub product_id: String,
    #[schema(example = 1, minimum = 1, maximum = 99)]
    pub quantity: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateOrderInput {
    pub customer_id: Uuid,
    pub payment_method: PaymentMethod,
    pub shipping_address: Option<String>,
    pub note: Option<String>,
    pub items: Vec<OrderItemInput>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct UpdateOrderInput {
    pub shipping_address: Option<String>,
    pub note: Option<String>,
    pub payment_method: Option<PaymentMethod>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ChangeStatusInput {
    pub new_status: OrderStatus,
    pub note: Option<String>,
}

/// Kết quả tính dòng hàng: danh sách dòng, tổng tiền, tổng số lượng.
#[derive(Debug, PartialEq)]
pub struct PricedLines {
    pub items: Vec<OrderItem>,
    pub total_amount: i64,
    pub item_count: i32,
}

/// Tính tiền từ danh mục và kiểm tra quy tắc dòng hàng (hàm thuần — dễ kiểm thử).
pub fn price_lines(order_id: Uuid, lines: &[OrderItemInput]) -> AppResult<PricedLines> {
    if lines.is_empty() {
        return Err(AppError::validation("Đơn hàng phải có ít nhất 1 sản phẩm"));
    }
    if lines.len() > MAX_ITEMS_PER_ORDER {
        return Err(AppError::validation(format!(
            "Tối đa {MAX_ITEMS_PER_ORDER} dòng sản phẩm / đơn"
        )));
    }
    let mut seen = HashSet::new();
    let mut items = Vec::with_capacity(lines.len());
    for (idx, line) in lines.iter().enumerate() {
        let product = catalog::find(line.product_id.trim()).ok_or_else(|| {
            AppError::validation(format!("Sản phẩm không tồn tại: {}", line.product_id))
        })?;
        if !seen.insert(product.product_id) {
            return Err(AppError::validation(format!(
                "Sản phẩm {} bị lặp — hãy tăng số lượng",
                product.product_id
            )));
        }
        if !(1..=MAX_QTY_PER_LINE).contains(&line.quantity) {
            return Err(AppError::validation(format!(
                "Số lượng phải từ 1 đến {MAX_QTY_PER_LINE}"
            )));
        }
        items.push(OrderItem {
            order_id,
            line_no: idx as i32 + 1,
            product_id: product.product_id.to_string(),
            product_name: product.product_name.to_string(),
            unit_price: product.unit_price,
            quantity: line.quantity,
            line_total: product.unit_price * i64::from(line.quantity),
        });
    }
    Ok(PricedLines {
        total_amount: items.iter().map(|i| i.line_total).sum(),
        item_count: items.iter().map(|i| i.quantity).sum(),
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(pid: &str, qty: i32) -> OrderItemInput {
        OrderItemInput {
            product_id: pid.into(),
            quantity: qty,
        }
    }

    #[test]
    fn computes_totals_from_catalog_prices() {
        let id = Uuid::new_v4();
        let priced = price_lines(id, &[line("SKU-ACC-001", 1), line("SKU-ACC-003", 3)]).unwrap();
        assert_eq!(priced.items.len(), 2);
        assert_eq!(priced.items[1].line_no, 2);
        assert_eq!(priced.items[1].line_total, 3 * 149_000);
        assert_eq!(priced.total_amount, 1_290_000 + 3 * 149_000);
        assert_eq!(priced.item_count, 4);
    }

    #[test]
    fn rejects_invalid_lines() {
        let id = Uuid::new_v4();
        assert!(price_lines(id, &[]).is_err());
        assert!(price_lines(id, &[line("UNKNOWN", 1)]).is_err());
        assert!(price_lines(id, &[line("SKU-ACC-001", 0)]).is_err());
        assert!(price_lines(id, &[line("SKU-ACC-001", 100)]).is_err());
        assert!(price_lines(id, &[line("SKU-ACC-001", 1), line("SKU-ACC-001", 2)]).is_err());
        let many: Vec<_> = catalog::PRODUCTS
            .iter()
            .take(21)
            .map(|p| line(p.product_id, 1))
            .collect();
        assert!(price_lines(id, &many).is_err());
    }

    #[test]
    fn payment_method_parses() {
        assert_eq!(
            "bank_transfer".parse::<PaymentMethod>().unwrap(),
            PaymentMethod::BankTransfer
        );
        assert!("CASH".parse::<PaymentMethod>().is_err());
    }
}
