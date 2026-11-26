-- =====================================================================
-- 05_advanced_queries.cql — Truy vấn NÂNG CAO trên Cassandra 5.0
-- Mỗi truy vấn kèm ghi chú: khái niệm minh họa + chi phí truy vấn.
-- =====================================================================
USE order_history;

-- A1. Range query trên clustering column: đơn của khách hàng trong tháng 11/2026
--     (lọc theo order_date ngay trong partition, dữ liệu đã sắp xếp sẵn trên đĩa)
SELECT order_date, order_id, status, total_amount
FROM orders_by_customer
WHERE customer_id = f71bd135-ec06-43b1-b3f2-9c6a4242c225
  AND order_date >= '2026-11-01 00:00:00+0700'
  AND order_date <  '2026-12-01 00:00:00+0700';

-- A2. Đảo thứ tự đọc (cũ nhất trước) — chỉ đảo được theo đúng thứ tự clustering đã khai báo
SELECT order_date, order_id, status
FROM orders_by_customer
WHERE customer_id = f71bd135-ec06-43b1-b3f2-9c6a4242c225
ORDER BY order_date ASC, order_id DESC
LIMIT 3;

-- A3. Hàm tổng hợp trong 1 partition: thống kê chi tiêu của 1 khách hàng
SELECT COUNT(*) AS so_don, SUM(total_amount) AS tong_chi_tieu,
       MIN(total_amount) AS don_nho_nhat, MAX(total_amount) AS don_lon_nhat,
       AVG(total_amount) AS gia_tri_tb      -- AVG trên bigint trả về bigint (chia nguyên)
FROM orders_by_customer
WHERE customer_id = f71bd135-ec06-43b1-b3f2-9c6a4242c225;

-- A4. GROUP BY partition key: doanh số theo từng khách hàng (full scan có kiểm soát, dùng cho báo cáo/demo)
SELECT customer_id, COUNT(*) AS so_don, SUM(total_amount) AS doanh_so
FROM orders_by_customer
GROUP BY customer_id;

-- A5. IN trên thành phần cuối của partition key: đơn DELIVERED trong 3 ngày 10–12/11
--     (coordinator gửi 3 truy vấn partition; nên giới hạn số phần tử IN)
SELECT order_day, order_date, order_id, customer_name, total_amount
FROM orders_by_status_day
WHERE status = 'DELIVERED' AND order_day IN ('2026-11-10', '2026-11-11', '2026-11-12');

-- A6. Đếm & tổng doanh thu cho từng ngày trong 1 trạng thái bằng GROUP BY trên partition key
SELECT status, order_day, COUNT(*) AS so_don, SUM(total_amount) AS doanh_thu
FROM orders_by_status_day
WHERE status = 'DELIVERED' AND order_day IN ('2026-11-10', '2026-11-11', '2026-11-12')
GROUP BY status, order_day;

-- A7. PER PARTITION LIMIT: đơn mới nhất của MỖI khách hàng
SELECT customer_id, order_date, order_id, status, total_amount
FROM orders_by_customer
PER PARTITION LIMIT 1;

-- A8. ALLOW FILTERING giới hạn TRONG 1 partition: đơn đã hủy của 1 khách hàng
--     Chi phí bị chặn bởi kích thước partition => chấp nhận được. Nếu bỏ điều kiện customer_id
--     thì sẽ quét toàn cụm — anti-pattern.
SELECT order_date, order_id, status, total_amount
FROM orders_by_customer
WHERE customer_id = f71bd135-ec06-43b1-b3f2-9c6a4242c225
  AND status = 'CANCELLED'
ALLOW FILTERING;

-- A9. Truy vấn lịch sử trong 1 khoảng thời gian bằng hàm timeuuid
SELECT toTimestamp(event_id) AS changed_at, old_status, new_status, changed_by
FROM order_history_by_order
WHERE order_id = bae936f8-26d1-41f1-a141-cdc27dda23a6
  AND event_id >= minTimeuuid('2026-09-01 00:00:00+0700')
  AND event_id <  maxTimeuuid('2026-12-31 23:59:59+0700');

-- A10. Metadata của cell: thời điểm ghi (WRITETIME, micro-giây) — cơ sở của Last-Write-Wins
SELECT order_id, status, WRITETIME(status) AS status_written_at, updated_at
FROM orders_by_id
WHERE order_id = bae936f8-26d1-41f1-a141-cdc27dda23a6;

-- A11. token(): xem giá trị hash Murmur3 của partition key — quyết định node lưu partition
SELECT token(customer_id) AS token_value, customer_id, full_name
FROM customers_by_id
LIMIT 10;

-- A12. Kết quả dạng JSON (hữu ích khi export / tích hợp API)
SELECT JSON order_id, customer_name, status, total_amount
FROM orders_by_id
WHERE order_id = bae936f8-26d1-41f1-a141-cdc27dda23a6;

-- A13. DISTINCT trên partition key: danh sách khách hàng ĐÃ có đơn hàng
SELECT DISTINCT customer_id FROM orders_by_customer;

-- A14. Tracing (cqlsh: TRACING ON; DBeaver: nút "Explain/Trace" trong SQL Editor PRO)
-- TRACING ON;
-- SELECT * FROM orders_by_id WHERE order_id = bae936f8-26d1-41f1-a141-cdc27dda23a6;
-- TRACING OFF;

-- A15. Consistency level (cqlsh). DBeaver/driver đặt qua thuộc tính kết nối.
-- CONSISTENCY;              -- xem mức hiện tại (mặc định ONE)
-- CONSISTENCY LOCAL_QUORUM; -- production RF=3: cần 2/3 replica xác nhận
-- CONSISTENCY ONE;

-- A16. (Tùy chọn, Cassandra 5.0) Truy vấn ad-hoc bằng Storage Attached Index — xem 02b_optional_sai_indexes.cql
-- SELECT order_id, customer_name, status, total_amount FROM orders_by_id
-- WHERE status = 'PENDING' AND total_amount > 1000000;
