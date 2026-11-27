//! Chính sách thử lại (Strategy pattern): tách "thử lại thế nào" khỏi "làm gì".
//! Chỉ dùng cho thao tác IDEMPOTENT — chạy lại nhiều lần cho cùng một kết quả.

use std::future::Future;
use std::time::Duration;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    /// Lần thử thứ n chờ `base_delay * n` (backoff tăng tuyến tính).
    pub base_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay: Duration::from_millis(150),
        }
    }
}

impl RetryPolicy {
    /// Chính sách không chờ — dùng trong kiểm thử.
    pub fn immediate(max_attempts: u32) -> Self {
        Self {
            max_attempts,
            base_delay: Duration::ZERO,
        }
    }

    /// Chạy `operation`; nếu lỗi thì thử lại tới `max_attempts` lần.
    pub async fn run<T, F, Fut>(&self, mut operation: F) -> AppResult<T>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = AppResult<T>>,
    {
        let mut last_error = None;
        for attempt in 1..=self.max_attempts {
            match operation().await {
                Ok(value) => return Ok(value),
                Err(e) => {
                    tracing::warn!(attempt, error = %e, "thao tác thất bại, thử lại");
                    last_error = Some(e);
                    tokio::time::sleep(self.base_delay * attempt).await;
                }
            }
        }
        Err(last_error.unwrap_or_else(|| AppError::internal("retry: max_attempts = 0")))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    #[tokio::test]
    async fn stops_after_first_success() {
        let calls = AtomicU32::new(0);
        let result = RetryPolicy::immediate(3)
            .run(|| async {
                let n = calls.fetch_add(1, Ordering::SeqCst);
                if n == 0 {
                    Err(AppError::Database("timeout".into()))
                } else {
                    Ok(42)
                }
            })
            .await;
        assert_eq!(result.unwrap(), 42);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn gives_up_after_max_attempts() {
        let calls = AtomicU32::new(0);
        let result: AppResult<()> = RetryPolicy::immediate(3)
            .run(|| async {
                calls.fetch_add(1, Ordering::SeqCst);
                Err(AppError::Database("down".into()))
            })
            .await;
        assert!(result.is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }
}
