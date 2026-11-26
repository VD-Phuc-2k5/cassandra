-- =====================================================================
-- 04_basic_queries.cql — Truy vấn CƠ BẢN (chạy được trong DBeaver SQL Editor và cqlsh)
-- Mọi truy vấn đều chỉ định đầy đủ partition key => đọc đúng 1 partition (hoặc vài partition).
-- ID mẫu lấy từ sample_data_reference.md.
-- =====================================================================
USE order_history;

-- B1. Tra cứu khách hàng theo mã (Q1) — đọc 1 partition
SELECT customer_id, full_name, email, phone, city, created_at
FROM customers_by_id
WHERE customer_id = f71bd135-ec06-43b1-b3f2-9c6a4242c225;

-- B2. Tra cứu khách hàng theo email (Q2)
SELECT * FROM customers_by_email WHERE email = 'mai.lyg@example.vn';

-- B3. Danh sách đơn của 1 khách hàng, mới nhất trước (Q3) — thứ tự do CLUSTERING ORDER quyết định
SELECT order_date, order_id, status, total_amount, item_count
FROM orders_by_customer
WHERE customer_id = f71bd135-ec06-43b1-b3f2-9c6a4242c225;

-- B4. 5 đơn gần nhất của khách hàng
SELECT order_date, order_id, status, total_amount
FROM orders_by_customer
WHERE customer_id = f71bd135-ec06-43b1-b3f2-9c6a4242c225
LIMIT 5;

-- B5. Chi tiết 1 đơn hàng (Q4)
SELECT * FROM orders_by_id WHERE order_id = bae936f8-26d1-41f1-a141-cdc27dda23a6;

-- B6. Sản phẩm của đơn hàng (Q5)
SELECT line_no, product_id, product_name, unit_price, quantity, line_total
FROM order_items_by_order
WHERE order_id = bae936f8-26d1-41f1-a141-cdc27dda23a6;

-- B7. Lịch sử trạng thái của đơn (Q6) — toTimestamp() trích thời điểm từ timeuuid
SELECT toTimestamp(event_id) AS changed_at, old_status, new_status, changed_by, note
FROM order_history_by_order
WHERE order_id = bae936f8-26d1-41f1-a141-cdc27dda23a6;

-- B8. Đơn DELIVERED tạo ngày 11/11/2026 (Q7)
SELECT order_date, order_id, customer_name, total_amount
FROM orders_by_status_day
WHERE status = 'DELIVERED' AND order_day = '2026-11-11';

-- B9. Đếm số khách hàng (full scan — chấp nhận được vì dữ liệu demo nhỏ, KHÔNG dùng trong ứng dụng)
SELECT COUNT(*) FROM customers_by_id;

-- B10. Xem cấu trúc bảng (cqlsh). Trong DBeaver: chuột phải bảng > Generate SQL > DDL
-- DESCRIBE TABLE orders_by_customer;
