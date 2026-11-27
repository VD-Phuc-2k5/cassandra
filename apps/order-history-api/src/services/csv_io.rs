//! Đọc / ghi CSV (hàm thuần, không đụng tới CSDL).

use uuid::Uuid;

use crate::domain::customer::{Customer, CustomerInput};
use crate::domain::order::StatusDayOrder;
use crate::error::{AppError, AppResult};

/// Một dòng CSV đã đọc: số dòng (tính cả header) + kết quả.
pub type ParsedCustomerRow = (usize, AppResult<(Option<Uuid>, CustomerInput)>);

/// Đọc CSV khách hàng có header. Bắt buộc `full_name`, `email`;
/// tùy chọn `customer_id`, `phone`, `address`, `city`. Bỏ qua BOM UTF-8 nếu có.
pub fn parse_customers(content: &[u8]) -> AppResult<Vec<ParsedCustomerRow>> {
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(content);
    let headers: Vec<String> = reader
        .headers()
        .map_err(|e| AppError::validation(format!("CSV không hợp lệ: {e}")))?
        .iter()
        .map(|h| h.trim_start_matches('\u{feff}').to_lowercase())
        .collect();
    let column = |name: &str| headers.iter().position(|h| h == name);
    let (Some(i_name), Some(i_email)) = (column("full_name"), column("email")) else {
        return Err(AppError::validation("CSV phải có cột full_name và email"));
    };
    let (i_id, i_phone, i_address, i_city) = (
        column("customer_id"),
        column("phone"),
        column("address"),
        column("city"),
    );

    let rows = reader
        .records()
        .enumerate()
        .map(|(idx, record)| {
            let line = idx + 2; // +1 header, +1 đánh số từ 1
            let parsed = record
                .map_err(|e| AppError::validation(format!("Dòng lỗi định dạng: {e}")))
                .and_then(|r| {
                    let get = |i: Option<usize>| {
                        i.and_then(|i| r.get(i))
                            .filter(|s| !s.is_empty())
                            .map(String::from)
                    };
                    let id = get(i_id)
                        .map(|s| {
                            Uuid::parse_str(&s)
                                .map_err(|_| AppError::validation("customer_id không phải UUID"))
                        })
                        .transpose()?;
                    let input = CustomerInput {
                        full_name: get(Some(i_name)).unwrap_or_default(),
                        email: get(Some(i_email)).unwrap_or_default(),
                        phone: get(i_phone),
                        address: get(i_address),
                        city: get(i_city),
                    };
                    Ok((id, input))
                });
            (line, parsed)
        })
        .collect();
    Ok(rows)
}

/// Ghi danh sách khách hàng ra CSV.
pub fn write_customers(customers: &[Customer]) -> AppResult<String> {
    let mut w = csv::Writer::from_writer(Vec::new());
    w.write_record([
        "customer_id",
        "full_name",
        "email",
        "phone",
        "address",
        "city",
        "created_at",
        "updated_at",
    ])?;
    for c in customers {
        w.write_record([
            c.customer_id.to_string(),
            c.full_name.clone(),
            c.email.clone(),
            c.phone.clone().unwrap_or_default(),
            c.address.clone().unwrap_or_default(),
            c.city.clone().unwrap_or_default(),
            c.created_at.map(|t| t.to_rfc3339()).unwrap_or_default(),
            c.updated_at.map(|t| t.to_rfc3339()).unwrap_or_default(),
        ])?;
    }
    into_string(w)
}

/// Ghi danh sách đơn (theo trạng thái + ngày) ra CSV.
pub fn write_orders(orders: &[StatusDayOrder]) -> AppResult<String> {
    let mut w = csv::Writer::from_writer(Vec::new());
    w.write_record([
        "order_id",
        "order_date",
        "status",
        "customer_id",
        "customer_name",
        "total_amount",
    ])?;
    for o in orders {
        w.write_record([
            o.order_id.to_string(),
            o.order_date.to_rfc3339(),
            o.status.to_string(),
            o.customer_id.to_string(),
            o.customer_name.clone().unwrap_or_default(),
            o.total_amount.to_string(),
        ])?;
    }
    into_string(w)
}

fn into_string(w: csv::Writer<Vec<u8>>) -> AppResult<String> {
    let bytes = w
        .into_inner()
        .map_err(|e| AppError::internal(e.to_string()))?;
    String::from_utf8(bytes).map_err(|e| AppError::internal(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_optional_columns_and_bom() {
        let csv = "\u{feff}customer_id,full_name,email,phone,address,city\n\
                   33671d35-a9b3-4d8c-9438-0890ccb13155,Phạm Quốc Châu,chau@example.vn,0866098818,\"82 Nguyễn Văn Linh, Hải Châu\",Đà Nẵng\n\
                   ,Lê An,an@example.vn,,,\n\
                   xyz,Bad Id,bad@example.vn,,,\n";
        let rows = parse_customers(csv.as_bytes()).unwrap();
        assert_eq!(rows.len(), 3);
        let (line, first) = &rows[0];
        assert_eq!(*line, 2);
        let (id, c) = first.as_ref().unwrap();
        assert!(id.is_some());
        assert_eq!(c.address.as_deref(), Some("82 Nguyễn Văn Linh, Hải Châu"));
        let (id2, c2) = rows[1].1.as_ref().unwrap();
        assert!(id2.is_none() && c2.phone.is_none());
        assert!(rows[2].1.is_err());
    }

    #[test]
    fn requires_mandatory_columns() {
        assert!(parse_customers(b"name,mail\nA,b@c.vn\n").is_err());
    }

    #[test]
    fn writes_header_and_rows() {
        let out = write_customers(&[]).unwrap();
        assert!(out.starts_with("customer_id,full_name,email"));
    }
}
