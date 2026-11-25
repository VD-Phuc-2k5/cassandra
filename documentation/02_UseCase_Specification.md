# Use Case Specification

Sơ đồ: `diagrams/usecase.png`. Mỗi use case liệt kê bảng Cassandra được dùng để truy vết từ nghiệp vụ tới thiết kế dữ liệu.

## UC01 — Đăng nhập

| Mục            | Nội dung                                                                                                                                                             |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tác nhân       | STAFF, ADMIN                                                                                                                                                         |
| Tiền điều kiện | Tài khoản tồn tại, đang hoạt động                                                                                                                                    |
| Luồng chính    | 1. Nhập tên đăng nhập, mật khẩu. 2. Hệ thống đọc `users_by_username`, so khớp Argon2id. 3. Trả token (12 giờ) và thông tin người dùng. 4. Chuyển tới trang Tổng quan |
| Luồng phụ      | 2a. Sai thông tin → 401 "Sai tên đăng nhập hoặc mật khẩu". 2b. Tài khoản bị khóa → 403                                                                               |
| Hậu điều kiện  | Mọi request sau gửi header `Authorization: Bearer`                                                                                                                   |

## UC02 — Tra cứu khách hàng

| Mục         | Nội dung                                                                                                                                                    |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tác nhân    | STAFF                                                                                                                                                       |
| Luồng chính | 1. Nhập UUID hoặc email. 2a. UUID → `customers_by_id`. 2b. Email → `customers_by_email` lấy `customer_id` → `customers_by_id`. 3. Hiển thị trang khách hàng |
| Luồng phụ   | Không tìm thấy → 404. Duyệt danh sách: paging state của driver, nút "Trang sau/Trang trước"                                                                 |

## UC03 — Thêm / sửa / xóa khách hàng

| Mục        | Nội dung                                                                                                                                                                                                       |
| ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tác nhân   | STAFF                                                                                                                                                                                                          |
| Luồng thêm | 1. Nhập họ tên, email, SĐT, địa chỉ. 2. Kiểm tra hợp lệ. 3. `INSERT INTO customers_by_email ... IF NOT EXISTS`. 4. `INSERT INTO customers_by_id`. 5. Hiển thị khách hàng mới (sơ đồ `seq_create_customer.png`) |
| Luồng sửa  | Đổi email: giữ chỗ email mới (LWT) → ghi `customers_by_id` → trả email cũ (LWT `DELETE ... IF customer_id = ?`). Chỉ đổi tên: cập nhật tên ở bảng email bằng LWT                                               |
| Luồng xóa  | Kiểm tra `orders_by_customer` (LIMIT 1); có đơn → 409; không có → xóa 2 bảng                                                                                                                                   |
| Ngoại lệ   | Email trùng → 409; dữ liệu sai → 400; ghi bước 4 lỗi → bù trừ (trả email)                                                                                                                                      |

## UC04 — Xem đơn của khách hàng

| Mục         | Nội dung                                                                                                                                                                                                        |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Luồng chính | Đọc partition `orders_by_customer(customer_id)`, thứ tự `order_date DESC`. Tùy chọn: khoảng ngày (range trên clustering column), trạng thái (`ALLOW FILTERING` trong 1 partition), "Tải thêm" theo paging state |

## UC05 — Xem chi tiết đơn

| Mục         | Nội dung                                                                                                                                                                                 |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Luồng chính | 3 truy vấn song song: `orders_by_id`, `order_items_by_order`, `order_history_by_order`; hiển thị thông tin, bảng sản phẩm, dòng thời gian lịch sử và các nút trạng thái hợp lệ tiếp theo |

## UC06 — Tìm đơn theo trạng thái & ngày

| Mục         | Nội dung                                                                                                                                                                              |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Luồng chính | 1. Chọn trạng thái, từ ngày, đến ngày. 2. Backend sinh danh sách partition `(status, day)`. 3. Đọc song song (tối đa 16 truy vấn đồng thời), hợp nhất, sắp xếp giảm dần, cắt 500 dòng |
| Ràng buộc   | ≤ 31 ngày khi có trạng thái; ≤ 7 ngày khi "Tất cả" (7 × 7 = 49 partition)                                                                                                             |

## UC07 — Tạo đơn hàng

| Mục            | Nội dung                                                                                                                                                          |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tiền điều kiện | Khách hàng tồn tại                                                                                                                                                |
| Luồng chính    | Chọn sản phẩm & số lượng, phương thức thanh toán, địa chỉ (mặc định từ khách hàng) → backend tính tiền → 1 logged batch ghi 5 bảng (sơ đồ `seq_create_order.png`) |
| Ngoại lệ       | Sản phẩm không tồn tại / trùng dòng / số lượng ngoài 1–99 → 400                                                                                                   |

## UC08 — Cập nhật trạng thái đơn

| Mục         | Nội dung                                                                                                                                                                                                                                                                                             |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Luồng chính | 1. Chọn trạng thái kế tiếp (+ ghi chú). 2. Kiểm tra máy trạng thái. 3. Pha 1 — LWT `IF status = <cũ>`. 4. Pha 2 — logged batch: cập nhật `orders_by_customer`, chuyển dòng giữa 2 partition `orders_by_status_day`, thêm sự kiện lịch sử. 5. Hiển thị trạng thái mới (sơ đồ `seq_change_status.png`) |
| Ngoại lệ    | Chuyển không hợp lệ → 409. LWT không áp dụng (đã bị người khác đổi) → 409 kèm trạng thái hiện tại. Pha 2 lỗi sau 3 lần → 500 + hướng dẫn UC14                                                                                                                                                        |

## UC09 — Sửa thông tin giao hàng

Chỉ khi PENDING/CONFIRMED. LWT `UPDATE orders_by_id ... IF status = <trạng thái đã đọc>`; nếu đổi phương thức thanh toán thì cập nhật bản sao ở `orders_by_customer`.

## UC10 — Xóa đơn hàng (ADMIN)

Chỉ PENDING/CANCELLED. Pha 1: `DELETE FROM orders_by_id ... IF status = ?`. Pha 2: logged batch xóa 4 bảng còn lại.

## UC11 — Xem tổng quan

`COUNT(*)`, `SUM(total_amount)` trên từng partition `(status, day)` của N ngày (mặc định 7).

## UC12 — Quản lý người dùng (ADMIN)

Tạo (`IF NOT EXISTS`), sửa/khóa/đặt lại mật khẩu (`IF EXISTS`), xóa (`IF EXISTS`). Không tự khóa/tự hạ quyền/tự xóa.

## UC13 — Export / Import CSV (ADMIN)

Export khách hàng (duyệt toàn bảng bằng paging), export đơn theo ngày (7 partition). Import khách hàng qua UC03 cho từng dòng; trả báo cáo số dòng thành công và lý do lỗi từng dòng.

## UC14 — Thông tin cụm, đồng bộ lại (ADMIN)

Đọc `system.local`, `system.peers`, `system_schema.keyspaces/tables`; `COUNT(*)` từng bảng (whitelist tên bảng). Resync: dựng lại `orders_by_customer` và `orders_by_status_day` của một đơn từ `orders_by_id`.

## UC15–UC17 — DBA (ngoài ứng dụng)

| UC                                 | Công cụ                                              | Tài liệu                                                                             |
| ---------------------------------- | ---------------------------------------------------- | ------------------------------------------------------------------------------------ |
| UC15 Quản trị schema, truy vấn CQL | DBeaver: Database Navigator, SQL Editor, Data Editor | `Database/04_basic_queries.cql`, `05_advanced_queries.cql`, `06_crud_operations.cql` |
| UC16 Import / Export               | DBeaver Data Transfer; `cqlsh COPY`                  | `Database/import_export/IMPORT_EXPORT.md`                                            |
| UC17 Backup / Restore              | `nodetool snapshot`, `nodetool import`               | `Database/backup_restore/BACKUP_RESTORE.md`                                          |
