# Từ điển dữ liệu (Data Dictionary)

Sinh tự động từ `Database/02_create_tables.cql`. Khóa: **PK** = partition key, **CK↑/CK↓** = clustering key tăng/giảm.

## customers_by_id

_Q1 - Tra cuu khach hang theo customer_id_

| Cột         | Kiểu      | Khóa | Mô tả                             |
| ----------- | --------- | ---- | --------------------------------- |
| customer_id | uuid      | PK   | Mã khách hàng (UUID v4)           |
| full_name   | text      |      | Họ tên                            |
| email       | text      |      | Email (chữ thường, duy nhất)      |
| phone       | text      |      | Số điện thoại 10 số               |
| address     | text      |      | Địa chỉ                           |
| city        | text      |      | Tỉnh/thành phố                    |
| created_at  | timestamp |      | Thời điểm tạo (UTC)               |
| updated_at  | timestamp |      | Thời điểm cập nhật gần nhất (UTC) |

## customers_by_email

_Q2 - Tra cuu khach hang theo email, rang buoc email duy nhat_

| Cột         | Kiểu | Khóa | Mô tả                        |
| ----------- | ---- | ---- | ---------------------------- |
| email       | text | PK   | Email (chữ thường, duy nhất) |
| customer_id | uuid |      | Mã khách hàng (UUID v4)      |
| full_name   | text |      | Họ tên                       |

## orders_by_customer

_Q3 - Don hang cua khach hang theo thoi gian (moi nhat truoc)_

| Cột            | Kiểu      | Khóa | Mô tả                                        |
| -------------- | --------- | ---- | -------------------------------------------- |
| customer_id    | uuid      | PK   | Mã khách hàng (UUID v4)                      |
| order_date     | timestamp | CK↓  | Thời điểm đặt hàng (UTC, độ chính xác ms)    |
| order_id       | uuid      | CK↑  | Mã đơn hàng (UUID v4)                        |
| status         | text      |      | Trạng thái hiện tại của đơn                  |
| total_amount   | bigint    |      | Tổng tiền đơn (VND)                          |
| item_count     | int       |      | Tổng số lượng sản phẩm                       |
| payment_method | text      |      | COD / BANK_TRANSFER / E_WALLET / CREDIT_CARD |

## orders_by_id

_Q4 - Chi tiet don hang theo order_id_

| Cột              | Kiểu      | Khóa | Mô tả                                        |
| ---------------- | --------- | ---- | -------------------------------------------- |
| order_id         | uuid      | PK   | Mã đơn hàng (UUID v4)                        |
| customer_id      | uuid      |      | Mã khách hàng (UUID v4)                      |
| customer_name    | text      |      | Tên khách hàng tại thời điểm đặt (ảnh chụp)  |
| order_date       | timestamp |      | Thời điểm đặt hàng (UTC, độ chính xác ms)    |
| status           | text      |      | Trạng thái hiện tại của đơn                  |
| total_amount     | bigint    |      | Tổng tiền đơn (VND)                          |
| item_count       | int       |      | Tổng số lượng sản phẩm                       |
| payment_method   | text      |      | COD / BANK_TRANSFER / E_WALLET / CREDIT_CARD |
| shipping_address | text      |      | Địa chỉ giao hàng                            |
| note             | text      |      | Ghi chú                                      |
| updated_at       | timestamp |      | Thời điểm cập nhật gần nhất (UTC)            |

## order_items_by_order

_Q5 - San pham thuoc don hang_

| Cột          | Kiểu   | Khóa | Mô tả                                   |
| ------------ | ------ | ---- | --------------------------------------- |
| order_id     | uuid   | PK   | Mã đơn hàng (UUID v4)                   |
| line_no      | int    | CK↑  | Số thứ tự dòng (1..20)                  |
| product_id   | text   |      | Mã sản phẩm (SKU)                       |
| product_name | text   |      | Tên sản phẩm tại thời điểm mua          |
| unit_price   | bigint |      | Đơn giá tại thời điểm mua (VND)         |
| quantity     | int    |      | Số lượng (1..99)                        |
| line_total   | bigint |      | Thành tiền dòng = unit_price × quantity |

## order_history_by_order

_Q6 - Lich su trang thai don hang (append-only)_

| Cột        | Kiểu     | Khóa | Mô tả                                           |
| ---------- | -------- | ---- | ----------------------------------------------- |
| order_id   | uuid     | PK   | Mã đơn hàng (UUID v4)                           |
| event_id   | timeuuid | CK↓  | Mã sự kiện (timeuuid) — mang thời điểm thay đổi |
| old_status | text     |      | Trạng thái trước (null nếu tạo đơn)             |
| new_status | text     |      | Trạng thái sau                                  |
| changed_by | text     |      | Người thực hiện (username / customer)           |
| note       | text     |      | Ghi chú                                         |

## orders_by_status_day

_Q7 - Don hang theo trang thai va ngay tao_

| Cột           | Kiểu      | Khóa | Mô tả                                       |
| ------------- | --------- | ---- | ------------------------------------------- |
| status        | text      | PK   | Trạng thái hiện tại của đơn                 |
| order_day     | date      | PK   | Ngày tạo đơn theo giờ VN (UTC+7) — bucket   |
| order_date    | timestamp | CK↓  | Thời điểm đặt hàng (UTC, độ chính xác ms)   |
| order_id      | uuid      | CK↑  | Mã đơn hàng (UUID v4)                       |
| customer_id   | uuid      |      | Mã khách hàng (UUID v4)                     |
| customer_name | text      |      | Tên khách hàng tại thời điểm đặt (ảnh chụp) |
| total_amount  | bigint    |      | Tổng tiền đơn (VND)                         |

## users_by_username

_Q8 - Nguoi dung ung dung_

| Cột           | Kiểu      | Khóa | Mô tả                             |
| ------------- | --------- | ---- | --------------------------------- |
| username      | text      | PK   | Tên đăng nhập (duy nhất)          |
| user_id       | uuid      |      | Mã người dùng                     |
| full_name     | text      |      | Họ tên                            |
| role          | text      |      | ADMIN / STAFF                     |
| password_hash | text      |      | Băm Argon2id (PHC string)         |
| active        | boolean   |      | Tài khoản đang hoạt động          |
| created_at    | timestamp |      | Thời điểm tạo (UTC)               |
| updated_at    | timestamp |      | Thời điểm cập nhật gần nhất (UTC) |
