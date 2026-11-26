# Database — Apache Cassandra 5.0, keyspace `order_history`

| File                        | Nội dung                                                                                                      |
| --------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `01_create_keyspace.cql`    | Keyspace (NetworkTopologyStrategy, datacenter1: 1)                                                            |
| `02_create_tables.cql`      | 8 bảng thiết kế theo truy vấn Q1–Q8                                                                           |
| `03_insert_sample_data.cql` | Dữ liệu mẫu: 40 KH, 320 đơn, 724 dòng SP, 1.503 sự kiện (sinh bởi `tools/generate_sample_data.py`, seed 2026) |
| `04_basic_queries.cql`      | 10 truy vấn cơ bản                                                                                            |
| `05_advanced_queries.cql`   | 16 truy vấn nâng cao                                                                                          |
| `06_crud_operations.cql`    | Thêm/sửa/xóa, LWT, logged batch, TTL                                                                          |
| `07_verify_data.cql`        | Đếm dòng & kiểm tra nhất quán                                                                                 |
| `init/init-db.sh`           | Script khởi tạo dùng bởi docker compose                                                                       |

## Nạp thủ công (khi không dùng docker compose init)

```bash
docker exec -i oh-cassandra cqlsh < 01_create_keyspace.cql
docker exec -i oh-cassandra cqlsh < 02_create_tables.cql
docker exec -i oh-cassandra cqlsh < 03_insert_sample_data.cql
docker exec -i oh-cassandra cqlsh < 07_verify_data.cql
```
