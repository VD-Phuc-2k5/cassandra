//! Khách hàng.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::validation as v;
use crate::error::AppError;

/// Khách hàng (dữ liệu đầy đủ, như lưu trong `customers_by_id`).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Customer {
    pub customer_id: Uuid,
    pub full_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Dữ liệu client gửi lên khi tạo / sửa khách hàng (chưa kiểm tra).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CustomerInput {
    #[schema(example = "Trần Thị Lan")]
    pub full_name: String,
    #[schema(example = "lan@example.vn")]
    pub email: String,
    #[schema(example = "0901234567")]
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
}

/// Dữ liệu khách hàng ĐÃ được kiểm tra và chuẩn hóa.
/// Chỉ tạo được qua `TryFrom<&CustomerInput>` => có trong tay một `CustomerDraft`
/// đồng nghĩa với dữ liệu hợp lệ ("parse, don't validate").
#[derive(Debug, Clone, PartialEq)]
pub struct CustomerDraft {
    pub full_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
}

impl TryFrom<&CustomerInput> for CustomerDraft {
    type Error = AppError;

    fn try_from(input: &CustomerInput) -> Result<Self, Self::Error> {
        Ok(Self {
            full_name: v::required_text(&input.full_name, "Họ tên", 100)?,
            email: v::email(&input.email)?,
            phone: v::phone(input.phone.as_deref())?,
            address: v::optional_text(input.address.as_deref(), "Địa chỉ", 200)?,
            city: v::optional_text(input.city.as_deref(), "Tỉnh/Thành phố", 60)?,
        })
    }
}

impl Customer {
    /// Tạo khách hàng mới từ dữ liệu đã kiểm tra.
    pub fn new(id: Uuid, draft: CustomerDraft, now: DateTime<Utc>) -> Self {
        Self {
            customer_id: id,
            full_name: draft.full_name,
            email: draft.email,
            phone: draft.phone,
            address: draft.address,
            city: draft.city,
            created_at: Some(now),
            updated_at: Some(now),
        }
    }

    /// Bản sao đã áp dụng thay đổi (giữ id và created_at).
    pub fn with_changes(&self, draft: CustomerDraft, now: DateTime<Utc>) -> Self {
        Self {
            created_at: self.created_at,
            ..Self::new(self.customer_id, draft, now)
        }
    }

    /// Địa chỉ giao hàng mặc định = địa chỉ + tỉnh/thành.
    pub fn default_shipping_address(&self) -> Option<String> {
        match (&self.address, &self.city) {
            (Some(a), Some(c)) => Some(format!("{a}, {c}")),
            (Some(a), None) => Some(a.clone()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str, email: &str, phone: Option<&str>) -> CustomerInput {
        CustomerInput {
            full_name: name.into(),
            email: email.into(),
            phone: phone.map(Into::into),
            address: Some("  12 Lê Lợi ".into()),
            city: None,
        }
    }

    #[test]
    fn draft_normalizes_fields() {
        let d =
            CustomerDraft::try_from(&input(" Trần Lan ", "LAN@Example.vn", Some("0901 234 567")))
                .unwrap();
        assert_eq!(d.full_name, "Trần Lan");
        assert_eq!(d.email, "lan@example.vn");
        assert_eq!(d.phone.as_deref(), Some("0901234567"));
        assert_eq!(d.address.as_deref(), Some("12 Lê Lợi"));
    }

    #[test]
    fn draft_rejects_bad_input() {
        assert!(CustomerDraft::try_from(&input("", "a@b.vn", None)).is_err());
        assert!(CustomerDraft::try_from(&input("A", "not-an-email", None)).is_err());
        assert!(CustomerDraft::try_from(&input("A", "a@b.vn", Some("12345"))).is_err());
    }

    #[test]
    fn with_changes_keeps_identity() {
        let t0 = Utc::now();
        let c = Customer::new(
            Uuid::new_v4(),
            CustomerDraft::try_from(&input("A", "a@b.vn", None)).unwrap(),
            t0,
        );
        let t1 = t0 + chrono::Duration::seconds(5);
        let c2 = c.with_changes(
            CustomerDraft::try_from(&input("B", "b@b.vn", None)).unwrap(),
            t1,
        );
        assert_eq!(c2.customer_id, c.customer_id);
        assert_eq!(c2.created_at, Some(t0));
        assert_eq!(c2.updated_at, Some(t1));
        assert_eq!(c2.full_name, "B");
        assert_eq!(c.default_shipping_address().as_deref(), Some("12 Lê Lợi"));
    }
}
