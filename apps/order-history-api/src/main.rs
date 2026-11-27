//! Điểm khởi động: chỉ làm "lắp ráp" (bootstrap), không chứa logic nghiệp vụ.

use order_history_api::{api, config::Config, infra::cassandra::Database, state::AppState};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_tracing();

    let config = Config::from_env()?;
    tracing::info!(consistency = ?config.consistency, "starting order-history-api");

    let database = Database::connect(&config).await?;
    let state = AppState::build(&config, database).await?;
    state
        .users
        .ensure_default_admin(&config.admin_password)
        .await?;

    let app = api::router(state);
    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    tracing::info!("listening on http://{}", config.bind_addr);
    tracing::info!("swagger ui: http://{}/swagger-ui", config.bind_addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,scylla=warn".into());
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

async fn shutdown_signal() {
    // axum ngừng nhận kết nối mới và chờ các request đang chạy hoàn tất
    if tokio::signal::ctrl_c().await.is_ok() {
        tracing::info!("shutting down");
    }
}
