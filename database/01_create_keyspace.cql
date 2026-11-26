-- =====================================================================
-- 01_create_keyspace.cql
-- Đề tài: Quản lý lịch sử đơn hàng TMĐT trên Apache Cassandra 5.0
-- Tạo keyspace order_history.
--
-- Môi trường thực nghiệm: 1 node (Docker), data center mặc định "datacenter1".
--   -> replication_factor = 1 vì chỉ có 1 node (RF không được lớn hơn số node
--      nếu muốn đọc/ghi ở mức QUORUM thành công).
-- Môi trường production (khuyến nghị): ≥ 3 node / DC, RF = 3,
--   đọc/ghi LOCAL_QUORUM  =>  R + W > RF  (2 + 2 > 3)  => đọc thấy bản ghi mới nhất.
-- Dùng NetworkTopologyStrategy ngay từ đầu để có thể mở rộng sang nhiều DC
-- mà không phải đổi chiến lược nhân bản.
-- =====================================================================

CREATE KEYSPACE IF NOT EXISTS order_history
WITH replication = {
    'class': 'NetworkTopologyStrategy',
    'datacenter1': 1
}
AND durable_writes = true;

-- Ví dụ cấu hình production (KHÔNG chạy trong môi trường 1 node):
-- ALTER KEYSPACE order_history
-- WITH replication = {'class': 'NetworkTopologyStrategy', 'dc_hcm': 3, 'dc_hn': 3};
