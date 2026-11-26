#!/usr/bin/env bash
set -euo pipefail
HOST=${CASSANDRA_HOST:-cassandra}

echo "[init] Chờ Cassandra tại $HOST:9042 ..."
until cqlsh "$HOST" -e "DESCRIBE KEYSPACES" >/dev/null 2>&1; do sleep 5; done

echo "[init] Tạo keyspace & bảng"
cqlsh "$HOST" -f /scripts/01_create_keyspace.cql
cqlsh "$HOST" -f /scripts/02_create_tables.cql

COUNT=$(cqlsh "$HOST" -e "SELECT COUNT(*) FROM order_history.customers_by_id;" | awk 'NR==4{print $1}')
if [ "${COUNT:-0}" = "0" ]; then
  echo "[init] Nạp dữ liệu mẫu (03_insert_sample_data.cql) ..."
  cqlsh "$HOST" -f /scripts/03_insert_sample_data.cql
else
  echo "[init] Đã có $COUNT khách hàng — bỏ qua nạp dữ liệu mẫu"
fi

echo "[init] Kiểm tra số dòng:"
cqlsh "$HOST" -f /scripts/07_verify_data.cql | grep -A2 -E "^ *(customers|orders|order_)" | grep -E "^ +[0-9]+" || true
echo "[init] Hoàn tất."
