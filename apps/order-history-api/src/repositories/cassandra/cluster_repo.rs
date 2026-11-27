//! Đọc metadata hệ thống của Cassandra (`system.local`, `system.peers`, `system_schema`).

use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use scylla::statement::Statement;
use scylla::DeserializeRow;

use crate::domain::cluster::{ClusterInfo, LocalNode, TableInfo, APP_TABLES};
use crate::error::{AppError, AppResult};
use crate::infra::cassandra::Database;
use crate::repositories::ClusterRepository;

#[derive(DeserializeRow)]
struct LocalRow {
    cluster_name: Option<String>,
    release_version: Option<String>,
    data_center: Option<String>,
    rack: Option<String>,
    partitioner: Option<String>,
    cql_version: Option<String>,
}

#[derive(DeserializeRow)]
struct TableRow {
    table_name: String,
    comment: Option<String>,
    default_time_to_live: Option<i32>,
    gc_grace_seconds: Option<i32>,
}

pub struct CassandraClusterRepository {
    db: Database,
    keyspace: String,
}

impl CassandraClusterRepository {
    pub fn new(db: Database, keyspace: String) -> Self {
        Self { db, keyspace }
    }

    async fn local_node(&self) -> AppResult<Option<LocalNode>> {
        let row = self
            .db
            .session()
            .query_unpaged(
                "SELECT cluster_name, release_version, data_center, rack, partitioner, cql_version FROM system.local",
                (),
            )
            .await?
            .into_rows_result()?
            .maybe_first_row::<LocalRow>()?;
        Ok(row.map(|r| LocalNode {
            cluster_name: r.cluster_name,
            release_version: r.release_version,
            data_center: r.data_center,
            rack: r.rack,
            partitioner: r.partitioner,
            cql_version: r.cql_version,
        }))
    }

    async fn peer_count(&self) -> AppResult<usize> {
        let rows = self
            .db
            .session()
            .query_unpaged("SELECT peer FROM system.peers", ())
            .await?
            .into_rows_result()?;
        Ok(rows.rows_num())
    }

    async fn replication(&self) -> AppResult<HashMap<String, String>> {
        let row = self
            .db
            .session()
            .query_unpaged(
                "SELECT replication FROM system_schema.keyspaces WHERE keyspace_name = ?",
                (self.keyspace.as_str(),),
            )
            .await?
            .into_rows_result()?
            .maybe_first_row::<(HashMap<String, String>,)>()?;
        Ok(row.map(|(r,)| r).unwrap_or_default())
    }

    async fn tables(&self) -> AppResult<Vec<TableInfo>> {
        let rows = self
            .db
            .session()
            .query_unpaged(
                "SELECT table_name, comment, default_time_to_live, gc_grace_seconds \
                 FROM system_schema.tables WHERE keyspace_name = ?",
                (self.keyspace.as_str(),),
            )
            .await?
            .into_rows_result()?;
        let tables = rows
            .rows::<TableRow>()?
            .map(|r| {
                r.map(|t| TableInfo {
                    table_name: t.table_name,
                    comment: t.comment,
                    default_time_to_live: t.default_time_to_live,
                    gc_grace_seconds: t.gc_grace_seconds,
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(tables)
    }
}

#[async_trait]
impl ClusterRepository for CassandraClusterRepository {
    async fn release_version(&self) -> AppResult<String> {
        Ok(self
            .local_node()
            .await?
            .and_then(|n| n.release_version)
            .unwrap_or_default())
    }

    async fn cluster_info(&self) -> AppResult<ClusterInfo> {
        // 4 truy vấn độc lập -> chạy song song
        let (local, peers, replication, tables) = tokio::try_join!(
            self.local_node(),
            self.peer_count(),
            self.replication(),
            self.tables()
        )?;
        Ok(ClusterInfo {
            local,
            node_count: peers + 1,
            keyspace: self.keyspace.clone(),
            replication,
            tables,
            app_consistency: format!("{:?}", self.db.consistency()),
        })
    }

    /// `COUNT(*)` toàn bảng = quét mọi partition. Chỉ dùng cho trang quản trị với dữ liệu nhỏ.
    async fn count_rows(&self, table: &str) -> AppResult<i64> {
        // Tên bảng không bind được bằng `?` => kiểm tra whitelist trước khi ghép chuỗi (chống CQL injection)
        if !APP_TABLES.contains(&table) {
            return Err(AppError::validation(format!("Bảng không hợp lệ: {table}")));
        }
        let mut stmt = Statement::new(format!("SELECT COUNT(*) FROM {}.{}", self.keyspace, table));
        stmt.set_request_timeout(Some(Duration::from_secs(30)));
        let row = self
            .db
            .session()
            .query_unpaged(stmt, ())
            .await?
            .into_rows_result()?
            .maybe_first_row::<(i64,)>()?;
        Ok(row.map(|(n,)| n).unwrap_or(0))
    }
}
