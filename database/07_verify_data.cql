-- =====================================================================
-- 07_verify_data.cql — Kiểm tra dữ liệu sau khi nạp / sau khi restore
-- So sánh với sample_data_reference.md:
--   customers_by_id = 40, customers_by_email = 40, orders_by_id = 320, orders_by_customer = 320,
--   orders_by_status_day = 320, order_items_by_order = 724, order_history_by_order = 1503
-- (COUNT(*) không có partition key là full scan: chỉ dùng cho dữ liệu nhỏ / kiểm tra.)
-- =====================================================================
USE order_history;

SELECT COUNT(*) AS customers_by_id        FROM customers_by_id;
SELECT COUNT(*) AS customers_by_email     FROM customers_by_email;
SELECT COUNT(*) AS orders_by_id           FROM orders_by_id;
SELECT COUNT(*) AS orders_by_customer     FROM orders_by_customer;
SELECT COUNT(*) AS orders_by_status_day   FROM orders_by_status_day;
SELECT COUNT(*) AS order_items_by_order   FROM order_items_by_order;
SELECT COUNT(*) AS order_history_by_order FROM order_history_by_order;

-- Kiểm tra nhất quán: tổng giá trị đơn phải bằng nhau ở 3 bảng nhân bản (= 3.037.535.000)
SELECT SUM(total_amount) FROM orders_by_id;
SELECT SUM(total_amount) FROM orders_by_customer;
SELECT SUM(total_amount) FROM orders_by_status_day;
