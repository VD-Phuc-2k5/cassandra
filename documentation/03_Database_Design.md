# Thiết kế cơ sở dữ liệu Cassandra

Sơ đồ: `diagrams/query_patterns.png`, `diagrams/data_model.png`, `diagrams/erd_mysql.png`

## 1. Phương pháp: Query-driven Data Modeling

1. Mô hình khái niệm (thực thể: Khách hàng, Đơn hàng, Dòng sản phẩm, Sự kiện trạng thái, Người dùng).
2. **Liệt kê truy vấn của ứng dụng** (application workflow).
3. Ánh xạ mỗi truy vấn → một bảng có partition key là điều kiện bằng (=) của truy vấn, clustering key là điều kiện sắp xếp/khoảng.
4. Mô hình vật lý: kiểu dữ liệu, thứ tự clustering, ước lượng kích thước partition.
5. Tinh chỉnh: bucketing, gộp/tách bảng, xác định cách đồng bộ bản sao.

## 2. Truy vấn nghiệp vụ

| Mã  | Truy vấn                                                 | Điều kiện                            | Sắp xếp      | Bảng                   |
| --- | -------------------------------------------------------- | ------------------------------------ | ------------ | ---------------------- |
| Q1  | Khách hàng theo mã                                       | customer_id = ?                      | —            | customers_by_id        |
| Q2  | Khách hàng theo email; kiểm tra email trùng              | email = ?                            | —            | customers_by_email     |
| Q3  | Đơn của khách hàng trong khoảng thời gian (± trạng thái) | customer_id = ?, order_date ∈ [a, b) | order_date ↓ | orders_by_customer     |
| Q4  | Chi tiết đơn                                             | order_id = ?                         | —            | orders_by_id           |
| Q5  | Sản phẩm trong đơn                                       | order_id = ?                         | line_no ↑    | order_items_by_order   |
| Q6  | Lịch sử trạng thái đơn                                   | order_id = ?                         | thời điểm ↓  | order_history_by_order |
| Q7  | Đơn theo trạng thái và ngày tạo; thống kê ngày           | status = ?, order_day = ?            | order_date ↓ | orders_by_status_day   |
| Q8  | Người dùng theo tên đăng nhập                            | username = ?                         | —            | users_by_username      |

## 3. Keyspace

```sql
CREATE KEYSPACE order_history WITH replication =
  {'class': 'NetworkTopologyStrategy', 'datacenter1': 1};
```

- NetworkTopologyStrategy ngay cả khi 1 DC: chuyển sang nhiều DC chỉ cần `ALTER KEYSPACE`.
- RF = 1 vì môi trường thực nghiệm 1 node. Production: RF = 3, đọc/ghi `LOCAL_QUORUM` (2 + 2 > 3 ⇒ đọc thấy bản ghi mới nhất, chịu được 1 node hỏng).

## 4. Từng bảng — lý do thiết kế

### 4.1 customers_by_id (Q1)

- PK `((customer_id))`: mỗi khách hàng 1 partition 1 dòng; UUIDv4 ngẫu nhiên phân bố đều trên vòng token.
- Phương án thay thế: dùng email làm khóa chính → đổi email phải xóa/tạo lại bản ghi và mọi tham chiếu; bị loại.

### 4.2 customers_by_email (Q2)

- PK `((email))` vừa phục vụ tra cứu vừa là "bảng ràng buộc duy nhất": `INSERT ... IF NOT EXISTS`.
- Chỉ chứa cột cần cho tra cứu nhanh (customer_id, full_name) → bản sao nhỏ, ít phải đồng bộ.
- Mọi lệnh ghi vào bảng này đều là LWT để không trộn timestamp Paxos với timestamp ghi thường.
- Phương án thay thế: secondary index / SAI trên `customers_by_id.email` → tra cứu được nhưng **không đảm bảo duy nhất**; bị loại.

### 4.3 orders_by_customer (Q3)

- PK `((customer_id), order_date, order_id)`, `CLUSTERING ORDER BY (order_date DESC, order_id ASC)`.
- `order_date DESC`: "mới nhất trước" đọc tuần tự từ đầu partition, `LIMIT n` rẻ.
- `order_id` trong clustering: 2 đơn cùng mili-giây không ghi đè nhau (khóa chính phải duy nhất — trong Cassandra INSERT trùng khóa là UPSERT âm thầm).
- Range `order_date >= ? AND order_date < ?` hợp lệ vì order_date là clustering column đầu tiên.
- Lọc trạng thái: `AND status = ? ALLOW FILTERING` — được chấp nhận vì đã cố định partition key; chi phí bị chặn bởi kích thước 1 partition.
- Kích thước: 1 khách hàng hiếm khi > vài nghìn đơn ⇒ ≈ 7 cột × vài nghìn dòng, rất xa ngưỡng 100.000 giá trị / 100 MB.

### 4.4 orders_by_id (Q4)

- PK `((order_id))`, chứa **toàn bộ** thông tin đơn ⇒ là **source of truth**; điều kiện LWT đặt trên bảng này.
- `customer_name` được nhân bản = ảnh chụp tại thời điểm đặt hàng (như hóa đơn).
- Phương án thay thế: gộp items vào bằng **static column** — PK `((order_id), line_no)` với thông tin đơn là cột `static` ⇒ 1 lần đọc ra cả đơn và sản phẩm. Không chọn để mỗi bảng có trách nhiệm rõ và dễ minh họa trong DBeaver; ghi nhận là hướng tối ưu.

### 4.5 order_items_by_order (Q5)

- PK `((order_id), line_no)`; `product_name`, `unit_price` là ảnh chụp giá lúc mua.
- Bảng chỉ ghi khi tạo đơn và xóa khi xóa đơn.

### 4.6 order_history_by_order (Q6)

- PK `((order_id), event_id)` với `event_id timeuuid`, `DESC`.
- timeuuid = thời điểm + phần ngẫu nhiên ⇒ vừa sắp xếp theo thời gian, vừa duy nhất (2 sự kiện cùng mili-giây không ghi đè), lấy thời điểm bằng `toTimestamp(event_id)`, lọc theo khoảng bằng `minTimeuuid/maxTimeuuid`.
- **Append-only**: không UPDATE ⇒ không tombstone do cập nhật, phù hợp nhật ký kiểm toán.
- Sinh event_id phía ứng dụng **trước** khi ghi ⇒ ghi lại (retry) vẫn là cùng một dòng (idempotent).

### 4.7 orders_by_status_day (Q7)

- PK `((status, order_day), order_date, order_id)`.
- Nếu chỉ dùng `status` làm partition key: partition `DELIVERED` tăng vô hạn và chỉ có 7 partition cho cả hệ thống ⇒ **hot partition** + vượt ngưỡng kích thước. **Bucketing theo ngày** giới hạn mỗi partition = số đơn 1 trạng thái trong 1 ngày.
- `order_day` = ngày theo giờ Việt Nam (UTC+7) của **ngày tạo đơn** (không phải ngày đổi trạng thái) ⇒ khi đổi trạng thái, đơn chuyển sang partition khác **cùng ngày**: `DELETE` dòng cũ + `INSERT` dòng mới trong cùng batch.
- Truy vấn khoảng ngày = đọc N partition song song (giới hạn 31 ngày) — đánh đổi có chủ đích.
- Mở rộng khi tải lớn: thêm `bucket` (0..k−1, ví dụ hash(order_id) % k) vào partition key để chia nhỏ ngày cao điểm.

### 4.8 users_by_username (Q8)

- PK `((username))`, tạo bằng `IF NOT EXISTS` ⇒ tên đăng nhập duy nhất.

## 5. Ánh xạ thao tác ghi → bảng

| Nghiệp vụ      | customers_by_id | customers_by_email | orders_by_id | orders_by_customer | orders_by_status_day | items | history | Cơ chế             |
| -------------- | --------------- | ------------------ | ------------ | ------------------ | -------------------- | ----- | ------- | ------------------ |
| Tạo KH         | I               | I (LWT)            |              |                    |                      |       |         | LWT + bù trừ       |
| Sửa KH         | U               | I/D/U (LWT)        |              |                    |                      |       |         | LWT + bù trừ       |
| Xóa KH         | D               | D (LWT)            |              | đọc kiểm tra       |                      |       |         |                    |
| Tạo đơn        |                 |                    | I            | I                  | I                    | I×N   | I       | 1 logged batch     |
| Đổi trạng thái |                 |                    | U (LWT)      | U                  | D + I                |       | I       | LWT → logged batch |
| Sửa giao hàng  |                 |                    | U (LWT)      | U (payment)        |                      |       |         | LWT → ghi thường   |
| Xóa đơn        |                 |                    | D (LWT)      | D                  | D                    | D     | D       | LWT → logged batch |

## 6. Nhất quán giữa các bảng nhân bản

1. **Logged batch** cho thao tác ghi nhiều bảng: atomic (tất cả hoặc không, nhờ batchlog), _không_ isolation — trong khoảnh khắc ngắn có thể đọc thấy bảng này đã cập nhật, bảng kia chưa.
2. **LWT trên bản ghi gốc** để tuần tự hóa các thay đổi tương tranh (compare-and-set). LWT không đi chung batch nhiều partition ⇒ tách 2 pha.
3. **Idempotent + retry**: giá trị ghi (kể cả event_id) xác định trước, chạy lại pha 2 không tạo dữ liệu thừa.
4. **Resync**: dựng lại bản sao từ `orders_by_id` khi pha 2 thất bại hẳn.
5. Bẫy đã tránh: trong _cùng_ batch, nếu DELETE và INSERT _cùng một dòng_ thì cùng timestamp ⇒ tombstone thắng. Thiết kế chỉ DELETE/INSERT ở hai partition khác nhau (trạng thái cũ ≠ mới).

## 7. Kiểu dữ liệu

| Kiểu          | Dùng cho                       | Lý do                                                                                                  |
| ------------- | ------------------------------ | ------------------------------------------------------------------------------------------------------ |
| uuid (v4)     | customer_id, order_id, user_id | Sinh phân tán không cần bộ đếm trung tâm; phân bố đều token                                            |
| timeuuid (v1) | event_id                       | Có thứ tự thời gian + duy nhất                                                                         |
| timestamp     | order_date, created_at…        | Độ chính xác mili-giây, lưu UTC; ứng dụng làm tròn về ms trước khi ghi vì order_date là clustering key |
| date          | order_day                      | Chỉ cần ngày; nhỏ gọn cho partition key                                                                |
| bigint        | tiền VND                       | VND không có phần lẻ ⇒ số nguyên chính xác tuyệt đối, cộng/SUM không sai số                            |
| text          | chuỗi                          | UTF-8, hỗ trợ tiếng Việt                                                                               |
| boolean       | active                         |                                                                                                        |

Từ điển dữ liệu chi tiết: `05_Data_Dictionary.md`.
