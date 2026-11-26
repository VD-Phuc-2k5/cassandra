use super::AppError;

macro_rules! impl_from_db_error {
    ($($err:ty),+ $(,)?) => {
        $(
            impl From<$err> for AppError {
                fn from(error: $err) -> Self {
                    Self::Database(error.to_string())
                }
            }
        )+
    };
}

impl_from_db_error!(
    scylla::errors::ExecutionError,
    scylla::errors::PrepareError,
    scylla::errors::PagerExecutionError,
    scylla::errors::IntoRowsResultError,
    scylla::errors::RowsError,
    scylla::errors::MaybeFirstRowError,
    scylla::errors::DeserializationError,
    scylla::errors::TypeCheckError,
    scylla::errors::NextRowError,
    scylla::errors::UseKeyspaceError,
);

impl From<csv::Error> for AppError {
    fn from(error: csv::Error) -> Self {
        Self::Internal(format!("CSV: {error}"))
    }
}
