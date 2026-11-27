//! Danh mục sản phẩm cố định (quản lý sản phẩm nằm NGOÀI phạm vi đề tài).
//!
//! Backend tự tính đơn giá & thành tiền từ danh mục này — không tin giá do client gửi.
//! Khi tạo đơn, tên và giá được "chụp" (snapshot) vào order_items_by_order nên đổi
//! danh mục về sau không làm sai lịch sử.

use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct Product {
    pub product_id: &'static str,
    pub product_name: &'static str,
    /// Đơn giá VND
    pub unit_price: i64,
}

const fn p(product_id: &'static str, product_name: &'static str, unit_price: i64) -> Product {
    Product {
        product_id,
        product_name,
        unit_price,
    }
}

pub const PRODUCTS: &[Product] = &[
    p("SKU-PHN-001", "Điện thoại Galaxy A55 128GB", 8_990_000),
    p("SKU-PHN-002", "Điện thoại Redmi Note 14 256GB", 6_490_000),
    p(
        "SKU-LAP-001",
        "Laptop văn phòng 14 inch Core i5",
        15_990_000,
    ),
    p(
        "SKU-LAP-002",
        "Laptop gaming 15.6 inch RTX 4050",
        24_490_000,
    ),
    p("SKU-ACC-001", "Tai nghe Bluetooth chống ồn", 1_290_000),
    p("SKU-ACC-002", "Sạc nhanh GaN 65W", 590_000),
    p("SKU-ACC-003", "Cáp USB-C 2m bọc dù", 149_000),
    p("SKU-ACC-004", "Chuột không dây công thái học", 459_000),
    p("SKU-ACC-005", "Bàn phím cơ 87 phím", 1_190_000),
    p("SKU-ACC-006", "Ốp lưng silicon", 99_000),
    p("SKU-HOM-001", "Nồi chiên không dầu 6L", 1_890_000),
    p("SKU-HOM-002", "Máy lọc không khí 40m2", 3_290_000),
    p("SKU-HOM-003", "Bình giữ nhiệt inox 750ml", 249_000),
    p("SKU-HOM-004", "Bộ dao nhà bếp 5 món", 690_000),
    p("SKU-FAS-001", "Áo thun cotton unisex", 199_000),
    p("SKU-FAS-002", "Quần jean nam slim fit", 459_000),
    p("SKU-FAS-003", "Giày sneaker trắng", 890_000),
    p("SKU-FAS-004", "Balo laptop chống nước", 549_000),
    p("SKU-BEA-001", "Kem chống nắng SPF50 50ml", 329_000),
    p("SKU-BEA-002", "Sữa rửa mặt dịu nhẹ 150ml", 189_000),
    p(
        "SKU-BOK-001",
        "Sách: Thiết kế hệ thống dữ liệu lớn",
        289_000,
    ),
    p("SKU-BOK-002", "Sách: Lập trình Rust cơ bản", 245_000),
    p("SKU-FOD-001", "Cà phê rang xay 500g", 165_000),
    p("SKU-FOD-002", "Trà ô long hộp 200g", 210_000),
    p("SKU-FOD-003", "Hạt điều rang muối 500g", 235_000),
];

pub fn find(product_id: &str) -> Option<&'static Product> {
    PRODUCTS.iter().find(|p| p.product_id == product_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_unique_prices_positive() {
        let ids: std::collections::HashSet<_> = PRODUCTS.iter().map(|p| p.product_id).collect();
        assert_eq!(ids.len(), PRODUCTS.len());
        assert!(PRODUCTS.iter().all(|p| p.unit_price > 0));
        assert!(find("SKU-ACC-003").is_some());
        assert!(find("NOPE").is_none());
    }
}
