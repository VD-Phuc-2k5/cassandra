//! Kết nối Apache Cassandra và các công cụ dùng chung cho tầng repository:
//! prepare câu lệnh, dựng logged batch (Builder pattern), đọc kết quả LWT.

use std::sync::Arc;
use std::time::Duration;

use scylla::client::session::Session;
use scylla::client::session_builder::SessionBuilder;
use scylla::response::query_result::QueryResult;
use scylla::serialize::row::SerializeRow;
use scylla::statement::batch::{Batch, BatchType};
use scylla::statement::prepared::PreparedStatement;
use scylla::statement::{Consistency, SerialConsistency};
use scylla::value::{CqlValue, Row};

use crate::config::Config;
use crate::error::{AppError, AppResult};

const CONNECT_RETRY_DELAY: Duration = Duration::from_secs(5);
const CONNECT_MAX_ATTEMPTS: u32 = 60;

/// Handle CSDL dùng chung. Clone rẻ (bên trong là `Arc`).
/// Một `Session` duy nhất cho toàn ứng dụng: Session tự quản lý connection pool,
/// định tuyến token-aware và an toàn khi dùng đồng thời từ nhiều task.
#[derive(Clone)]
pub struct Database {
    session: Arc<Session>,
    consistency: Consistency,
}

impl Database {
    /// Kết nối và chờ đến khi keyspace đã có schema (container Cassandra khởi động chậm,
    /// schema được nạp bởi một tiến trình khác).
    pub async fn connect(cfg: &Config) -> anyhow::Result<Self> {
        for attempt in 1..=CONNECT_MAX_ATTEMPTS {
            match Self::try_connect(cfg).await {
                Ok(db) => return Ok(db),
                Err(e) => {
                    tracing::warn!(attempt, error = %e, "Cassandra chưa sẵn sàng, thử lại sau 5s")
                }
            }
            tokio::time::sleep(CONNECT_RETRY_DELAY).await;
        }
        anyhow::bail!("Cassandra/keyspace không sẵn sàng sau {CONNECT_MAX_ATTEMPTS} lần thử")
    }

    async fn try_connect(cfg: &Config) -> anyhow::Result<Self> {
        let session = SessionBuilder::new()
            .known_nodes(&cfg.cassandra_nodes)
            .connection_timeout(Duration::from_secs(5))
            .build()
            .await?;
        if !schema_ready(&session, &cfg.keyspace).await? {
            anyhow::bail!("keyspace '{}' chưa có schema", cfg.keyspace);
        }
        session.use_keyspace(&cfg.keyspace, false).await?;
        tracing::info!(nodes = ?cfg.cassandra_nodes, keyspace = %cfg.keyspace, "connected to Cassandra");
        Ok(Self {
            session: Arc::new(session),
            consistency: cfg.consistency,
        })
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn consistency(&self) -> Consistency {
        self.consistency
    }

    /// Prepare câu lệnh với consistency mặc định của ứng dụng.
    /// Prepared statement: server parse 1 lần; về sau chỉ gửi id + giá trị bind
    /// (nhanh hơn, chống CQL injection, driver biết partition key để định tuyến).
    pub async fn prepare(&self, cql: &str) -> AppResult<PreparedStatement> {
        let mut ps = self.session.prepare(cql).await?;
        ps.set_consistency(self.consistency);
        Ok(ps)
    }

    /// Prepare câu lệnh Lightweight Transaction (`IF ...`): pha Paxos dùng LOCAL_SERIAL.
    pub async fn prepare_lwt(&self, cql: &str) -> AppResult<PreparedStatement> {
        let mut ps = self.prepare(cql).await?;
        ps.set_serial_consistency(Some(SerialConsistency::LocalSerial));
        Ok(ps)
    }

    /// Bắt đầu dựng một LOGGED batch.
    pub fn logged_batch(&self) -> BatchBuilder {
        let mut batch = Batch::new(BatchType::Logged);
        batch.set_consistency(self.consistency);
        BatchBuilder {
            batch,
            values: Vec::new(),
        }
    }

    /// Thực thi batch: tất cả câu lệnh được áp dụng, hoặc không câu nào.
    pub async fn execute_batch(&self, builder: BatchBuilder) -> AppResult<()> {
        if builder.values.is_empty() {
            return Ok(());
        }
        self.session.batch(&builder.batch, builder.values).await?;
        Ok(())
    }

    /// Thực thi một LWT và đọc cột `[applied]`.
    pub async fn execute_lwt(
        &self,
        stmt: &PreparedStatement,
        values: impl SerializeRow,
    ) -> AppResult<LwtOutcome> {
        let result = self.session.execute_unpaged(stmt, values).await?;
        LwtOutcome::from_result(result)
    }
}

async fn schema_ready(session: &Session, keyspace: &str) -> anyhow::Result<bool> {
    let rows = session
        .query_unpaged(
            "SELECT table_name FROM system_schema.tables WHERE keyspace_name = ? AND table_name = 'users_by_username'",
            (keyspace,),
        )
        .await?
        .into_rows_result()?;
    Ok(rows.rows_num() > 0)
}

/// Giá trị bind của một câu lệnh trong batch. Các câu lệnh có kiểu tham số khác nhau
/// nên phải "xóa kiểu" (type erasure) bằng trait object.
type BoxedValues = Box<dyn SerializeRow + Send + Sync>;

/// Builder gom nhiều câu lệnh (thường trên nhiều bảng nhân bản) vào MỘT logged batch.
pub struct BatchBuilder {
    batch: Batch,
    values: Vec<BoxedValues>,
}

impl BatchBuilder {
    /// Thêm một câu lệnh cùng giá trị bind. Trả về `&mut Self` để có thể gọi nối tiếp.
    pub fn add<V>(&mut self, stmt: &PreparedStatement, values: V) -> &mut Self
    where
        V: SerializeRow + Send + Sync + 'static,
    {
        self.batch.append_statement(stmt.clone());
        self.values.push(Box::new(values));
        self
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// Kết quả của Lightweight Transaction.
#[derive(Debug, PartialEq)]
pub struct LwtOutcome {
    /// `true` nếu điều kiện IF đúng và lệnh đã được áp dụng.
    pub applied: bool,
    /// Khi không áp dụng: giá trị hiện tại của các cột trong điều kiện.
    pub current: Vec<Option<CqlValue>>,
}

impl LwtOutcome {
    fn from_result(result: QueryResult) -> AppResult<Self> {
        let row: Row = result
            .into_rows_result()?
            .maybe_first_row::<Row>()?
            .ok_or_else(|| AppError::Database("LWT không trả về cột [applied]".into()))?;
        Self::from_columns(row.columns)
    }

    fn from_columns(columns: Vec<Option<CqlValue>>) -> AppResult<Self> {
        let mut cols = columns.into_iter();
        match cols.next() {
            Some(Some(CqlValue::Boolean(applied))) => Ok(Self {
                applied,
                current: cols.collect(),
            }),
            other => Err(AppError::Database(format!(
                "cột [applied] không hợp lệ: {other:?}"
            ))),
        }
    }

    /// Giá trị text hiện tại ở vị trí `idx` (khi LWT không được áp dụng).
    pub fn current_text(&self, idx: usize) -> Option<String> {
        match self.current.get(idx) {
            Some(Some(CqlValue::Text(s))) => Some(s.clone()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_applied_and_current_values() {
        let ok = LwtOutcome::from_columns(vec![Some(CqlValue::Boolean(true))]).unwrap();
        assert!(ok.applied && ok.current.is_empty());

        let rejected = LwtOutcome::from_columns(vec![
            Some(CqlValue::Boolean(false)),
            Some(CqlValue::Text("CONFIRMED".into())),
        ])
        .unwrap();
        assert!(!rejected.applied);
        assert_eq!(rejected.current_text(0).as_deref(), Some("CONFIRMED"));

        assert!(LwtOutcome::from_columns(vec![Some(CqlValue::Int(1))]).is_err());
    }
}
