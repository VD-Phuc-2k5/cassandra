-- =====================================================================
-- 02_create_tables.cql
-- Thiết kế theo Query-driven Data Modeling: mỗi bảng phục vụ 1 nhóm truy vấn.
-- Quy ước chung:
--   * Mọi timestamp lưu theo UTC. order_day (kiểu date) tính theo giờ Việt Nam (UTC+7).
--   * Tiền tệ: VND, kiểu bigint (VND không có phần lẻ => số nguyên, chính xác tuyệt đối).
--   * Trạng thái đơn: PENDING, CONFIRMED, PROCESSING, SHIPPING, DELIVERED, CANCELLED, RETURNED.
-- =====================================================================

USE order_history;

-- ---------------------------------------------------------------------
-- Q1: Tra cứu khách hàng theo mã (customer_id)
-- Partition key: customer_id  -> mỗi khách hàng là 1 partition 1 dòng.
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS customers_by_id (
    customer_id  uuid,
    full_name    text,
    email        text,
    phone        text,
    address      text,
    city         text,
    created_at   timestamp,
    updated_at   timestamp,
    PRIMARY KEY ((customer_id))
) WITH comment = 'Q1 - Tra cuu khach hang theo customer_id';

-- ---------------------------------------------------------------------
-- Q2: Tra cứu khách hàng theo email + đảm bảo email là duy nhất
-- (INSERT ... IF NOT EXISTS - Lightweight Transaction trên partition email).
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS customers_by_email (
    email        text,
    customer_id  uuid,
    full_name    text,
    PRIMARY KEY ((email))
) WITH comment = 'Q2 - Tra cuu khach hang theo email, rang buoc email duy nhat';

-- ---------------------------------------------------------------------
-- Q3: Danh sách đơn hàng của 1 khách hàng, mới nhất trước, lọc theo khoảng thời gian.
-- Partition key : customer_id
-- Clustering    : order_date DESC, order_id ASC (order_id để 2 đơn cùng thời điểm không ghi đè nhau)
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS orders_by_customer (
    customer_id     uuid,
    order_date      timestamp,
    order_id        uuid,
    status          text,
    total_amount    bigint,
    item_count      int,
    payment_method  text,
    PRIMARY KEY ((customer_id), order_date, order_id)
) WITH CLUSTERING ORDER BY (order_date DESC, order_id ASC)
  AND comment = 'Q3 - Don hang cua khach hang theo thoi gian (moi nhat truoc)';

-- ---------------------------------------------------------------------
-- Q4: Chi tiết 1 đơn hàng theo order_id.
-- customer_name được nhân bản (denormalization) = "ảnh chụp" tên KH tại thời điểm đặt hàng.
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS orders_by_id (
    order_id          uuid,
    customer_id       uuid,
    customer_name     text,
    order_date        timestamp,
    status            text,
    total_amount      bigint,
    item_count        int,
    payment_method    text,
    shipping_address  text,
    note              text,
    updated_at        timestamp,
    PRIMARY KEY ((order_id))
) WITH comment = 'Q4 - Chi tiet don hang theo order_id';

-- ---------------------------------------------------------------------
-- Q5: Danh sách sản phẩm của 1 đơn hàng, theo thứ tự dòng.
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS order_items_by_order (
    order_id      uuid,
    line_no       int,
    product_id    text,
    product_name  text,
    unit_price    bigint,
    quantity      int,
    line_total    bigint,
    PRIMARY KEY ((order_id), line_no)
) WITH CLUSTERING ORDER BY (line_no ASC)
  AND comment = 'Q5 - San pham thuoc don hang';

-- ---------------------------------------------------------------------
-- Q6: Lịch sử thay đổi trạng thái của 1 đơn, mới nhất trước.
-- event_id kiểu timeuuid: vừa mang thời điểm (lấy bằng toTimestamp()),
-- vừa duy nhất => 2 sự kiện cùng mili-giây không ghi đè nhau. Bảng chỉ INSERT (append-only).
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS order_history_by_order (
    order_id     uuid,
    event_id     timeuuid,
    old_status   text,
    new_status   text,
    changed_by   text,
    note         text,
    PRIMARY KEY ((order_id), event_id)
) WITH CLUSTERING ORDER BY (event_id DESC)
  AND comment = 'Q6 - Lich su trang thai don hang (append-only)';

-- ---------------------------------------------------------------------
-- Q7: Tìm đơn theo trạng thái và ngày tạo đơn.
-- Partition key kép (status, order_day): "bucketing" theo ngày để partition không phình vô hạn.
-- Khi đơn đổi trạng thái: DELETE dòng ở partition cũ + INSERT vào partition mới (cùng logged batch).
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS orders_by_status_day (
    status         text,
    order_day      date,
    order_date     timestamp,
    order_id       uuid,
    customer_id    uuid,
    customer_name  text,
    total_amount   bigint,
    PRIMARY KEY ((status, order_day), order_date, order_id)
) WITH CLUSTERING ORDER BY (order_date DESC, order_id ASC)
  AND comment = 'Q7 - Don hang theo trang thai va ngay tao';

-- ---------------------------------------------------------------------
-- Q8: Quản lý người dùng tối thiểu (đăng nhập, phân vai ADMIN/STAFF).
-- ---------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS users_by_username (
    username       text,
    user_id        uuid,
    full_name      text,
    role           text,
    password_hash  text,
    active         boolean,
    created_at     timestamp,
    updated_at     timestamp,
    PRIMARY KEY ((username))
) WITH comment = 'Q8 - Nguoi dung ung dung';
