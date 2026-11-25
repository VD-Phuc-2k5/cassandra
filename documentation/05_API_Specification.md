# API Specification (REST, JSON)

- Base URL: `http://localhost:8080` (qua frontend: `http://localhost:3000/api/...`)
- Xác thực: `Authorization: Bearer <token>` cho mọi endpoint trừ `/api/health`, `/api/auth/login`.
- Định dạng lỗi chung:

```json
{
  "error": {
    "code": "CONFLICT",
    "message": "Email lan@example.vn đã được sử dụng"
  }
}
```

| HTTP | code                            | Khi nào                                                       |
| ---- | ------------------------------- | ------------------------------------------------------------- |
| 400  | VALIDATION_ERROR                | Dữ liệu sai định dạng / vượt giới hạn                         |
| 401  | UNAUTHORIZED                    | Thiếu/sai/hết hạn token, tài khoản bị khóa                    |
| 403  | FORBIDDEN                       | STAFF gọi chức năng ADMIN                                     |
| 404  | NOT_FOUND                       | Không tìm thấy tài nguyên                                     |
| 409  | CONFLICT                        | Vi phạm quy tắc nghiệp vụ, email/username trùng, xung đột LWT |
| 500  | DATABASE_ERROR / INTERNAL_ERROR | Lỗi truy vấn / lỗi khác                                       |
| 503  | DATABASE_UNAVAILABLE            | Mất kết nối Cassandra, timeout                                |

Thời gian: ISO-8601 UTC (`2026-11-22T14:07:16.120Z`). Ngày: `YYYY-MM-DD` theo giờ Việt Nam. Tiền: số nguyên VND.

## 1. Hệ thống & xác thực

| Method | Path            | Quyền     | Mô tả                                                         |
| ------ | --------------- | --------- | ------------------------------------------------------------- |
| GET    | /api/health     | công khai | `{"status":"UP","cassandra_version":"5.0.x"}` hoặc 503 `DOWN` |
| POST   | /api/auth/login | công khai | Body `{username, password}` → `{token, user}`                 |
| GET    | /api/auth/me    | đăng nhập | `{username, role}`                                            |
| GET    | /api/products   | đăng nhập | Danh mục sản phẩm cố định                                     |

## 2. Khách hàng

| Method | Path                                                                | Mô tả                                                         | Bảng                                 |
| ------ | ------------------------------------------------------------------- | ------------------------------------------------------------- | ------------------------------------ |
| GET    | /api/customers?page_size=20&page_token=                             | Trang khách hàng `{items, next_page_token}`; page_size 1..100 | customers_by_id                      |
| GET    | /api/customers/lookup?email=                                        | Tra theo email                                                | customers_by_email → customers_by_id |
| GET    | /api/customers/{id}                                                 | Chi tiết                                                      | customers_by_id                      |
| POST   | /api/customers                                                      | Tạo → 201                                                     | LWT email + insert                   |
| PUT    | /api/customers/{id}                                                 | Cập nhật toàn bộ trường sửa được                              |                                      |
| DELETE | /api/customers/{id}                                                 | 204; 409 nếu đã có đơn                                        |                                      |
| GET    | /api/customers/{id}/orders?from=&to=&status=&page_size=&page_token= | Đơn của KH, mới nhất trước                                    | orders_by_customer                   |

Body tạo/sửa:

```json
{
  "full_name": "Trần Thị Lan",
  "email": "lan@example.vn",
  "phone": "0901234567",
  "address": "12 Lê Lợi, Quận 1",
  "city": "TP. Hồ Chí Minh"
}
```

## 3. Đơn hàng

| Method | Path                                    | Quyền     | Mô tả                                                                                 |
| ------ | --------------------------------------- | --------- | ------------------------------------------------------------------------------------- |
| GET    | /api/orders?status=&from=YYYY-MM-DD&to= | đăng nhập | Theo trạng thái + ngày; ≤31 ngày (có status), ≤7 ngày (không status); tối đa 500 dòng |
| POST   | /api/orders                             | đăng nhập | Tạo đơn → 201 `OrderDetail`                                                           |
| GET    | /api/orders/{id}                        | đăng nhập | `{order, items, history, allowed_next_statuses}`                                      |
| PATCH  | /api/orders/{id}                        | đăng nhập | Sửa `shipping_address`, `note`, `payment_method` (chỉ PENDING/CONFIRMED)              |
| POST   | /api/orders/{id}/status                 | đăng nhập | Body `{new_status, note?}`                                                            |
| GET    | /api/orders/{id}/history                | đăng nhập | Lịch sử, mới nhất trước                                                               |
| DELETE | /api/orders/{id}                        | ADMIN     | Chỉ PENDING/CANCELLED → 204                                                           |
| GET    | /api/dashboard?day=&days=7              | đăng nhập | Thống kê N ngày (1..31) × 7 trạng thái                                                |

Body tạo đơn:

```json
{
  "customer_id": "f71bd135-ec06-43b1-b3f2-9c6a4242c225",
  "payment_method": "COD",
  "shipping_address": "414 Đồng Khởi, TP. Biên Hòa",
  "note": "Giao giờ hành chính",
  "items": [
    { "product_id": "SKU-ACC-001", "quantity": 1 },
    { "product_id": "SKU-ACC-003", "quantity": 2 }
  ]
}
```

Ví dụ `OrderDetail` (rút gọn):

```json
{ "order": { "order_id": "…", "status": "PENDING", "total_amount": 1588000, "item_count": 3, … },
  "items": [ { "line_no": 1, "product_id": "SKU-ACC-001", "unit_price": 1290000, "quantity": 1, "line_total": 1290000 }, … ],
  "history": [ { "event_id": "…", "changed_at": "…", "old_status": null, "new_status": "PENDING", "changed_by": "admin" } ],
  "allowed_next_statuses": ["CONFIRMED", "CANCELLED"] }
```

## 4. Người dùng (ADMIN)

| Method | Path                  | Mô tả                                     |
| ------ | --------------------- | ----------------------------------------- |
| GET    | /api/users            | Danh sách (không trả password_hash)       |
| POST   | /api/users            | `{username, full_name, role: ADMIN        | STAFF, password}` → 201; 409 nếu trùng |
| PUT    | /api/users/{username} | `{full_name?, role?, active?, password?}` |
| DELETE | /api/users/{username} | 204; không tự xóa                         |

## 5. Quản trị dữ liệu (ADMIN)

| Method | Path                              | Mô tả                                                                          |
| ------ | --------------------------------- | ------------------------------------------------------------------------------ |
| GET    | /api/admin/cluster                | Phiên bản, DC, rack, số node, replication, danh sách bảng, consistency của app |
| GET    | /api/admin/tables/{table}/count   | `COUNT(*)` (whitelist 8 bảng)                                                  |
| POST   | /api/admin/orders/{id}/resync     | Dựng lại bản sao từ orders_by_id                                               |
| GET    | /api/admin/export/customers.csv   | CSV UTF-8 có BOM                                                               |
| GET    | /api/admin/export/orders.csv?day= | CSV đơn của 1 ngày                                                             |
| POST   | /api/admin/import/customers       | multipart, field `file` → `{total_rows, imported, errors[]}`                   |
