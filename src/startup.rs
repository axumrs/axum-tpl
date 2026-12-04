use tracing_subscriber::{layer::SubscriberExt as _, util::SubscriberInitExt as _};

use crate::config;

pub fn load_config() -> anyhow::Result<config::Config> {
    config::Config::load()
}

pub fn init_log(log: &Option<String>) {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                if let Some(log_lv) = log {
                    log_lv.into()
                } else {
                    format!("{}=debug", env!("CARGO_CRATE_NAME")).into()
                }
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}

pub async fn connect_database(dsn: &str, max_conns: impl Into<u32>) -> sqlx::Result<sqlx::PgPool> {
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(max_conns.into())
        .connect(dsn)
        .await
}
