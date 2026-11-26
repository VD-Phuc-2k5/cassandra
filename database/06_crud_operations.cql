-- =====================================================================
-- 06_crud_operations.cql — Thêm / Sửa / Xóa và ghi đồng thời nhiều bảng nhân bản
-- Chạy TỪNG KHỐI theo thứ tự, kiểm tra kết quả sau mỗi khối (SELECT đi kèm).
-- =====================================================================
USE order_history;

-- ---------------------------------------------------------------------
-- C1. THÊM khách hàng mới — email duy nhất nhờ Lightweight Transaction (Paxos)
-- Bước 1: "giữ chỗ" email. Kết quả cột [applied] = True nếu email chưa tồn tại.
INSERT INTO customers_by_email (email, customer_id, full_name)
VALUES ('demo.crud@example.vn', 11111111-2222-4333-8444-555555555555, 'Khách Hàng Demo')
IF NOT EXISTS;

-- Bước 2: ghi bản ghi chính (chỉ thực hiện khi bước 1 [applied] = True)
INSERT INTO customers_by_id (customer_id, full_name, email, phone, address, city, created_at, updated_at)
VALUES (11111111-2222-4333-8444-555555555555, 'Khách Hàng Demo', 'demo.crud@example.vn',
        '0901234567', '12 Lê Lợi, Quận 1', 'TP. Hồ Chí Minh', toTimestamp(now()), toTimestamp(now()));

SELECT * FROM customers_by_id WHERE customer_id = 11111111-2222-4333-8444-555555555555;

-- Thử chèn trùng email => [applied] = False, trả về bản ghi đang tồn tại
INSERT INTO customers_by_email (email, customer_id, full_name)
VALUES ('demo.crud@example.vn', 99999999-9999-4999-8999-999999999999, 'Người Khác')
IF NOT EXISTS;

-- ---------------------------------------------------------------------
-- C2. SỬA thông tin khách hàng (cột không thuộc khóa)
UPDATE customers_by_id
SET phone = '0909999888', address = '99 Nguyễn Huệ, Quận 1', updated_at = toTimestamp(now())
WHERE customer_id = 11111111-2222-4333-8444-555555555555;

SELECT customer_id, phone, address, updated_at FROM customers_by_id
WHERE customer_id = 11111111-2222-4333-8444-555555555555;

-- Lưu ý: UPDATE trong Cassandra là UPSERT — nếu khóa chưa tồn tại sẽ TẠO dòng mới.
-- Muốn "chỉ sửa khi tồn tại" phải dùng: UPDATE ... IF EXISTS;

-- ---------------------------------------------------------------------
-- C3. TẠO ĐƠN HÀNG — 1 nghiệp vụ ghi vào 5 bảng => LOGGED BATCH (atomic: tất cả hoặc không)
BEGIN BATCH
  INSERT INTO orders_by_id (order_id, customer_id, customer_name, order_date, status, total_amount,
                            item_count, payment_method, shipping_address, note, updated_at)
  VALUES (aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee, 11111111-2222-4333-8444-555555555555, 'Khách Hàng Demo',
          '2026-11-23 10:00:00+0700', 'PENDING', 1439000, 2, 'COD',
          '99 Nguyễn Huệ, Quận 1, TP. Hồ Chí Minh', 'Đơn tạo bằng CQL', '2026-11-23 10:00:00+0700');
  INSERT INTO orders_by_customer (customer_id, order_date, order_id, status, total_amount, item_count, payment_method)
  VALUES (11111111-2222-4333-8444-555555555555, '2026-11-23 10:00:00+0700',
          aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee, 'PENDING', 1439000, 2, 'COD');
  INSERT INTO orders_by_status_day (status, order_day, order_date, order_id, customer_id, customer_name, total_amount)
  VALUES ('PENDING', '2026-11-23', '2026-11-23 10:00:00+0700', aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee,
          11111111-2222-4333-8444-555555555555, 'Khách Hàng Demo', 1439000);
  INSERT INTO order_items_by_order (order_id, line_no, product_id, product_name, unit_price, quantity, line_total)
  VALUES (aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee, 1, 'SKU-ACC-001', 'Tai nghe Bluetooth chống ồn', 1290000, 1, 1290000);
  INSERT INTO order_items_by_order (order_id, line_no, product_id, product_name, unit_price, quantity, line_total)
  VALUES (aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee, 2, 'SKU-ACC-003', 'Cáp USB-C 2m bọc dù', 149000, 1, 149000);
  INSERT INTO order_history_by_order (order_id, event_id, old_status, new_status, changed_by, note)
  VALUES (aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee, now(), null, 'PENDING', 'admin', 'Tạo đơn');
APPLY BATCH;

SELECT * FROM orders_by_id WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;
SELECT * FROM orders_by_status_day WHERE status = 'PENDING' AND order_day = '2026-11-23';

-- ---------------------------------------------------------------------
-- C4. CẬP NHẬT TRẠNG THÁI PENDING -> CONFIRMED (2 pha)
-- Pha 1: Compare-and-Set trên bản ghi gốc (LWT). Chỉ thành công nếu trạng thái hiện tại đúng là PENDING
--        => chặn 2 nhân viên đồng thời chuyển cùng 1 đơn sang 2 trạng thái khác nhau.
UPDATE orders_by_id SET status = 'CONFIRMED', updated_at = toTimestamp(now())
WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee
IF status = 'PENDING';

-- Pha 2: đồng bộ các bảng nhân bản + ghi lịch sử bằng LOGGED BATCH
--        (LWT không thể nằm chung batch nhiều partition => tách 2 pha).
BEGIN BATCH
  UPDATE orders_by_customer SET status = 'CONFIRMED'
  WHERE customer_id = 11111111-2222-4333-8444-555555555555
    AND order_date = '2026-11-23 10:00:00+0700' AND order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;
  DELETE FROM orders_by_status_day
  WHERE status = 'PENDING' AND order_day = '2026-11-23'
    AND order_date = '2026-11-23 10:00:00+0700' AND order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;
  INSERT INTO orders_by_status_day (status, order_day, order_date, order_id, customer_id, customer_name, total_amount)
  VALUES ('CONFIRMED', '2026-11-23', '2026-11-23 10:00:00+0700', aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee,
          11111111-2222-4333-8444-555555555555, 'Khách Hàng Demo', 1439000);
  INSERT INTO order_history_by_order (order_id, event_id, old_status, new_status, changed_by, note)
  VALUES (aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee, now(), 'PENDING', 'CONFIRMED', 'admin', 'Xác nhận đơn');
APPLY BATCH;

SELECT toTimestamp(event_id) AS changed_at, old_status, new_status, changed_by
FROM order_history_by_order WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;

-- Thử chuyển lại từ PENDING (đã sai trạng thái) => [applied] = False, trả về status hiện tại = CONFIRMED
UPDATE orders_by_id SET status = 'CANCELLED'
WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee
IF status = 'PENDING';

-- ---------------------------------------------------------------------
-- C5. Cập nhật có thời hạn (TTL): ghi chú tạm tự hết hạn sau 120 giây
UPDATE orders_by_id USING TTL 120 SET note = 'Ghi chú tạm, tự xóa sau 2 phút'
WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;
SELECT note, TTL(note) FROM orders_by_id WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;

-- ---------------------------------------------------------------------
-- C6. XÓA ĐƠN HÀNG — xóa ở MỌI bảng chứa bản sao (logged batch). Xóa tạo tombstone.
BEGIN BATCH
  DELETE FROM orders_by_id WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;
  DELETE FROM orders_by_customer
  WHERE customer_id = 11111111-2222-4333-8444-555555555555
    AND order_date = '2026-11-23 10:00:00+0700' AND order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;
  DELETE FROM orders_by_status_day
  WHERE status = 'CONFIRMED' AND order_day = '2026-11-23'
    AND order_date = '2026-11-23 10:00:00+0700' AND order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;
  DELETE FROM order_items_by_order WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;
  DELETE FROM order_history_by_order WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;
APPLY BATCH;

SELECT * FROM orders_by_id WHERE order_id = aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee;   -- 0 dòng

-- C7. XÓA khách hàng demo (cả 2 bảng)
BEGIN BATCH
  DELETE FROM customers_by_id WHERE customer_id = 11111111-2222-4333-8444-555555555555;
  DELETE FROM customers_by_email WHERE email = 'demo.crud@example.vn';
APPLY BATCH;

-- C8. Xóa một CỘT (không xóa dòng)
-- DELETE note FROM orders_by_id WHERE order_id = <id>;
