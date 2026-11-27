//! Máy trạng thái của đơn hàng (State Machine).
//!
//! ```text
//! PENDING -> CONFIRMED -> PROCESSING -> SHIPPING -> DELIVERED -> RETURNED
//!    \___________\_____________\______-> CANCELLED
//! ```

string_enum! {
    /// Trạng thái của đơn hàng.
    pub enum OrderStatus ("Trạng thái") {
        Pending => "PENDING",
        Confirmed => "CONFIRMED",
        Processing => "PROCESSING",
        Shipping => "SHIPPING",
        Delivered => "DELIVERED",
        Cancelled => "CANCELLED",
        Returned => "RETURNED",
    }
}

impl OrderStatus {
    /// Các trạng thái được phép chuyển tới từ trạng thái hiện tại.
    pub fn allowed_next(&self) -> &'static [OrderStatus] {
        use OrderStatus::*;
        match self {
            Pending => &[Confirmed, Cancelled],
            Confirmed => &[Processing, Cancelled],
            Processing => &[Shipping, Cancelled],
            Shipping => &[Delivered],
            Delivered => &[Returned],
            Cancelled | Returned => &[],
        }
    }

    pub fn can_transition_to(&self, next: OrderStatus) -> bool {
        self.allowed_next().contains(&next)
    }

    /// Chỉ sửa địa chỉ / ghi chú / thanh toán khi đơn chưa vào kho xử lý.
    pub fn is_editable(&self) -> bool {
        matches!(self, OrderStatus::Pending | OrderStatus::Confirmed)
    }

    /// Chỉ xóa đơn chưa phát sinh xử lý hoặc đã hủy (lịch sử giao dịch thật phải được giữ).
    pub fn is_deletable(&self) -> bool {
        matches!(self, OrderStatus::Pending | OrderStatus::Cancelled)
    }

    /// Doanh thu ghi nhận không tính đơn đã hủy / trả hàng.
    pub fn counts_as_revenue(&self) -> bool {
        !matches!(self, OrderStatus::Cancelled | OrderStatus::Returned)
    }
}

#[cfg(test)]
mod tests {
    use super::OrderStatus::{self, *};

    #[test]
    fn happy_path_transitions() {
        assert!(Pending.can_transition_to(Confirmed));
        assert!(Confirmed.can_transition_to(Processing));
        assert!(Processing.can_transition_to(Shipping));
        assert!(Shipping.can_transition_to(Delivered));
        assert!(Delivered.can_transition_to(Returned));
    }

    #[test]
    fn rejects_invalid_transitions() {
        assert!(!Pending.can_transition_to(Delivered)); // nhảy cóc
        assert!(!Shipping.can_transition_to(Cancelled)); // đang giao không được hủy
        assert!(!Delivered.can_transition_to(Pending)); // quay lui
        assert!(Cancelled.allowed_next().is_empty());
        for s in OrderStatus::ALL {
            assert!(
                !s.can_transition_to(*s),
                "{s} không được chuyển sang chính nó"
            );
        }
    }

    #[test]
    fn parse_and_display_roundtrip() {
        for s in OrderStatus::ALL {
            assert_eq!(s.as_str().parse::<OrderStatus>().unwrap(), *s);
            assert_eq!(s.to_string(), s.as_str());
        }
        assert_eq!(" shipping ".parse::<OrderStatus>().unwrap(), Shipping);
        assert!("PAID".parse::<OrderStatus>().is_err());
    }

    #[test]
    fn edit_delete_revenue_rules() {
        assert!(Pending.is_editable() && Confirmed.is_editable() && !Shipping.is_editable());
        assert!(Pending.is_deletable() && Cancelled.is_deletable() && !Delivered.is_deletable());
        assert!(Delivered.counts_as_revenue() && !Returned.counts_as_revenue());
    }

    #[test]
    fn serializes_as_screaming_snake() {
        assert_eq!(
            serde_json::to_string(&Processing).unwrap(),
            "\"PROCESSING\""
        );
    }
}
