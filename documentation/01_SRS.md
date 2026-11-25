# Software Requirements Specification (SRS)

## Hệ thống quản lý lịch sử đơn hàng thương mại điện tử trên Apache Cassandra

Phiên bản 1.0 — 23/11/2026

## 1. Giới thiệu

### 1.1 Mục đích

Tài liệu đặc tả yêu cầu của ứng dụng minh họa phục vụ đồ án "Tìm hiểu công cụ DBeaver để quản trị và khai thác CSDL Cassandra – Quản lý lịch sử đơn hàng thương mại điện tử". Ứng dụng là phương tiện để kiểm chứng thiết kế dữ liệu Cassandra, không phải một hệ thống thương mại điện tử hoàn chỉnh.

### 1.2 Phạm vi

| Trong phạm vi                                               | Ngoài phạm vi                            |
| ----------------------------------------------------------- | ---------------------------------------- |
| Khách hàng, đơn hàng, dòng sản phẩm, lịch sử trạng thái     | Thanh toán, vận chuyển thực tế, giỏ hàng |
| Tra cứu, tìm kiếm, lọc theo thời gian/trạng thái            | Quản lý kho, sản phẩm, khuyến mãi        |
| Thêm/sửa/xóa theo quy tắc nghiệp vụ                         | Phân quyền chi tiết, OAuth, SSO          |
| Quản lý người dùng tối thiểu (ADMIN/STAFF)                  | Đa ngôn ngữ, đa tiền tệ                  |
| Export/Import CSV, thông tin cụm, đồng bộ lại bảng nhân bản | Benchmark hiệu năng có kiểm soát         |

### 1.3 Thuật ngữ

| Thuật ngữ          | Giải thích                                                     |
| ------------------ | -------------------------------------------------------------- |
| Partition key (K)  | Cột quyết định partition và node lưu trữ (qua hàm băm Murmur3) |
| Clustering key (C) | Cột quyết định thứ tự các dòng trong một partition             |
| Bảng nhân bản      | Bảng chứa bản sao dữ liệu được tổ chức theo một truy vấn khác  |
| LWT                | Lightweight Transaction — câu lệnh `IF ...` dùng Paxos         |
| Logged batch       | Lô câu lệnh được ghi vào batchlog để đảm bảo tất cả hoặc không |
| Source of truth    | `orders_by_id` — bản ghi gốc của đơn hàng                      |

## 2. Mô tả tổng quan

### 2.1 Người dùng

| Vai trò | Mô tả                                          | Quyền                                                                                            |
| ------- | ---------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| STAFF   | Nhân viên chăm sóc khách hàng / vận hành đơn   | Tra cứu, quản lý khách hàng, tạo đơn, cập nhật trạng thái, sửa thông tin giao hàng               |
| ADMIN   | Quản trị ứng dụng                              | Toàn bộ quyền STAFF + xóa đơn, quản lý người dùng, export/import, xem thông tin cụm, đồng bộ lại |
| DBA     | Người quản trị CSDL (không đăng nhập ứng dụng) | Dùng DBeaver, cqlsh, nodetool: quản trị schema, truy vấn, import/export, backup/restore          |

### 2.2 Môi trường vận hành

- Docker Compose trên máy cá nhân (Windows/macOS/Linux), RAM ≥ 4 GB.
- Apache Cassandra 5.0 (1 node), backend Rust/Axum, frontend Next.js 16.
- Trình duyệt Chrome/Edge/Firefox bản hiện hành. DBeaver bản Lite/Enterprise/Ultimate hoặc Academic.

### 2.3 Giả định và ràng buộc

- C1. Apache Cassandra là CSDL duy nhất; không cài MySQL (MySQL chỉ dùng để so sánh trên lý thuyết).
- C2. ScyllaDB Rust Driver chỉ là thư viện kết nối, tương thích giao thức CQL của Cassandra.
- C3. Mọi thời điểm lưu UTC; "ngày nghiệp vụ" tính theo giờ Việt Nam (UTC+7).
- C4. Tiền tệ VND, lưu kiểu số nguyên (bigint).
- C5. Danh mục sản phẩm cố định trong mã nguồn (ngoài phạm vi), backend tự tính giá.

## 3. Yêu cầu chức năng

| Mã    | Yêu cầu                                                                                        | Ưu tiên | Bảng Cassandra                                             |
| ----- | ---------------------------------------------------------------------------------------------- | ------- | ---------------------------------------------------------- |
| FR-01 | Đăng nhập bằng tên đăng nhập/mật khẩu; phiên có hạn 12 giờ                                     | Cao     | users_by_username                                          |
| FR-02 | Tra cứu khách hàng theo mã (UUID)                                                              | Cao     | customers_by_id                                            |
| FR-03 | Tra cứu khách hàng theo email                                                                  | Cao     | customers_by_email                                         |
| FR-04 | Xem danh sách khách hàng theo trang (paging state, không OFFSET)                               | TB      | customers_by_id                                            |
| FR-05 | Thêm khách hàng; email phải duy nhất                                                           | Cao     | customers_by_email (LWT), customers_by_id                  |
| FR-06 | Sửa thông tin khách hàng, kể cả đổi email                                                      | TB      | 2 bảng khách hàng                                          |
| FR-07 | Xóa khách hàng chỉ khi chưa có đơn hàng                                                        | TB      | 2 bảng khách hàng, orders_by_customer                      |
| FR-08 | Xem đơn của một khách hàng, mới nhất trước, lọc theo khoảng ngày và trạng thái, phân trang     | Cao     | orders_by_customer                                         |
| FR-09 | Xem chi tiết đơn: thông tin, sản phẩm, lịch sử trạng thái                                      | Cao     | orders_by_id, order_items_by_order, order_history_by_order |
| FR-10 | Tìm đơn theo trạng thái và khoảng ngày tạo (≤ 31 ngày nếu chọn trạng thái; ≤ 7 ngày nếu không) | Cao     | orders_by_status_day                                       |
| FR-11 | Tạo đơn (1–20 dòng sản phẩm, số lượng 1–99) với trạng thái PENDING                             | Cao     | 5 bảng đơn hàng                                            |
| FR-12 | Ghi nhận trạng thái mới theo máy trạng thái; lưu lịch sử người đổi, thời điểm, ghi chú         | Cao     | orders_by_id (LWT) + 3 bảng                                |
| FR-13 | Chặn ghi đè khi hai người đồng thời đổi trạng thái cùng một đơn                                | Cao     | orders_by_id (LWT)                                         |
| FR-14 | Sửa địa chỉ giao hàng/ghi chú/thanh toán khi đơn ở PENDING hoặc CONFIRMED                      | TB      | orders_by_id, orders_by_customer                           |
| FR-15 | Xóa đơn (ADMIN) chỉ khi PENDING hoặc CANCELLED, xóa ở mọi bảng                                 | TB      | 5 bảng đơn hàng                                            |
| FR-16 | Tổng quan: số đơn & doanh thu theo ngày × trạng thái                                           | TB      | orders_by_status_day (COUNT/SUM)                           |
| FR-17 | Quản lý người dùng (ADMIN): tạo, khóa/mở, đặt lại mật khẩu, đổi vai trò, xóa                   | TB      | users_by_username                                          |
| FR-18 | Export CSV khách hàng; export CSV đơn của một ngày                                             | TB      | customers_by_id, orders_by_status_day                      |
| FR-19 | Import CSV khách hàng qua tầng nghiệp vụ, báo cáo dòng lỗi                                     | TB      | 2 bảng khách hàng                                          |
| FR-20 | Xem thông tin cụm (phiên bản, DC, replication, danh sách bảng), đếm dòng bảng                  | Thấp    | system.local, system_schema                                |
| FR-21 | Đồng bộ lại bảng nhân bản của một đơn từ bản ghi gốc                                           | TB      | orders_by_customer, orders_by_status_day                   |
| FR-22 | Health check công khai cho biết backend kết nối được Cassandra                                 | TB      | system.local                                               |

## 4. Yêu cầu phi chức năng

| Mã                          | Yêu cầu                                                                                   | Cách đáp ứng                                                                              |
| --------------------------- | ----------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| NFR-01 Truy vấn             | Mọi truy vấn nghiệp vụ chỉ định partition key; không quét toàn bảng trong luồng nghiệp vụ | Query-driven modeling; quét toàn bảng chỉ ở chức năng quản trị/export có chủ đích         |
| NFR-02 Kích thước partition | Không có partition tăng không giới hạn theo thời gian                                     | Bucketing `(status, order_day)`; partition theo khách hàng/đơn có kích thước tự nhiên nhỏ |
| NFR-03 Nhất quán            | Các bảng nhân bản không lệch nhau vĩnh viễn                                               | Logged batch, LWT, retry idempotent, chức năng resync                                     |
| NFR-04 Bảo mật              | Mật khẩu băm Argon2id; token ký HMAC-SHA256; prepared statement chống CQL injection       | `auth.rs`, `db.rs`                                                                        |
| NFR-05 Khả năng mở rộng     | Có thể tăng số node mà không đổi mã nguồn                                                 | NetworkTopologyStrategy; consistency cấu hình bằng biến môi trường                        |
| NFR-06 Triển khai           | Một lệnh khởi chạy toàn bộ                                                                | `docker compose up -d --build`                                                            |
| NFR-07 Khả năng bảo trì     | Tách tầng Routes/Services/Repositories; có unit test                                      | 31 unit test Rust, lint frontend                                                          |
| NFR-08 Khả dụng giao diện   | Giao diện tiếng Việt, hiển thị giờ Việt Nam, định dạng tiền VND                           | `lib/format.ts`                                                                           |
| NFR-09 Minh bạch kỹ thuật   | Giao diện hiển thị câu CQL/bảng được dùng cho mỗi thao tác                                | Thành phần `CqlHint`                                                                      |

## 5. Quy tắc nghiệp vụ

| Mã    | Quy tắc                                                                                                                                                        |
| ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BR-01 | Email khách hàng là duy nhất (không phân biệt hoa thường)                                                                                                      |
| BR-02 | Máy trạng thái: PENDING→CONFIRMED→PROCESSING→SHIPPING→DELIVERED→RETURNED; PENDING/CONFIRMED/PROCESSING→CANCELLED; CANCELLED và RETURNED là trạng thái kết thúc |
| BR-03 | Tên khách hàng, tên và đơn giá sản phẩm trong đơn là "ảnh chụp" tại thời điểm đặt; sửa khách hàng không làm đổi đơn cũ                                         |
| BR-04 | Doanh thu ghi nhận không tính đơn CANCELLED, RETURNED                                                                                                          |
| BR-05 | Không xóa khách hàng đã có đơn; không xóa đơn đã phát sinh xử lý (lịch sử giao dịch phải được giữ)                                                             |
| BR-06 | Người dùng không thể tự khóa, tự hạ quyền hoặc tự xóa tài khoản của mình                                                                                       |
