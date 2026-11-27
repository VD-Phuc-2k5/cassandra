/**
 * Chú thích kỹ thuật hiển thị dưới mỗi chức năng: thao tác đang đọc/ghi bảng Cassandra nào.
 * Gom một chỗ để trang chỉ lo hiển thị và nội dung minh họa luôn nhất quán.
 */
import type { OrderStatus } from './api/types';

export const CQL = {
  dashboard: (days: number) =>
    `Mỗi ô = 1 truy vấn trên 1 partition:
  SELECT COUNT(*), SUM(total_amount) FROM orders_by_status_day WHERE status = ? AND order_day = ?
=> ${days} ngày × 7 trạng thái = ${days * 7} truy vấn chạy song song, không quét toàn bảng.`,

  customerList: (pageSize: number) =>
    `SELECT ... FROM customers_by_id   -- duyệt bằng paging state, page_size = ${pageSize}`,

  customerCreate: `1) INSERT INTO customers_by_email ... IF NOT EXISTS   -- LWT: email duy nhất
2) INSERT INTO customers_by_id ...`,

  customerOrders: (opts: { hasRange: boolean; status?: OrderStatus }) =>
    'SELECT ... FROM orders_by_customer WHERE customer_id = ?' +
    (opts.hasRange ? ' AND order_date >= ? AND order_date < ?' : '') +
    (opts.status
      ? ` AND status = '${opts.status}' ALLOW FILTERING   -- lọc trong 1 partition`
      : ''),

  orderById: 'SELECT * FROM orders_by_id WHERE order_id = ?   -- 1 partition',

  orderSearch: (statusCount: number, days: number) =>
    `SELECT ... FROM orders_by_status_day WHERE status = ? AND order_day = ?
=> ${statusCount * days} partition (${statusCount} trạng thái × ${days} ngày), đọc song song rồi hợp nhất ở backend`,

  orderCreate: `BEGIN BATCH   -- logged batch: 5 bảng được ghi nguyên tử
  INSERT INTO orders_by_id ...;  INSERT INTO orders_by_customer ...;  INSERT INTO orders_by_status_day ...;
  INSERT INTO order_items_by_order ... (mỗi dòng);  INSERT INTO order_history_by_order ... ('PENDING')
APPLY BATCH;`,

  orderStatusChange: (current: OrderStatus) =>
    `Pha 1 (LWT):  UPDATE orders_by_id SET status = ? ... IF status = '${current}'
Pha 2 (logged batch):  UPDATE orders_by_customer · DELETE + INSERT orders_by_status_day · INSERT order_history_by_order`,

  orderItems: 'SELECT ... FROM order_items_by_order WHERE order_id = ?',

  orderHistory:
    'SELECT ... FROM order_history_by_order WHERE order_id = ?   -- CLUSTERING ORDER BY (event_id DESC)',

  userCreate:
    'INSERT INTO users_by_username (...) VALUES (...) IF NOT EXISTS   -- LWT chống trùng tên đăng nhập',

  cluster:
    'SELECT ... FROM system.local;  SELECT replication FROM system_schema.keyspaces WHERE keyspace_name = ?',

  exports: `customers: duyệt toàn bảng bằng paging của driver
orders: 7 partition orders_by_status_day của ngày đã chọn`,

  importCustomers:
    'Mỗi dòng: LWT giữ chỗ email (customers_by_email) rồi ghi customers_by_id — giữ nguyên ràng buộc nghiệp vụ',
} as const;
