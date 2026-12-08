use tracing_subscriber::{layer::SubscriberExt as _, util::SubscriberInitExt as _};

use crate::config;

pub fn load_config() -> anyhow::Result<config::Config> {
    config::Config::load()
}

pub fn init_log() {
    let default_filter = format!(
        "info,{}=debug",
        env!("CARGO_CRATE_NAME").replace('-', "_")
    );
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| default_filter.into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}

{% if use_db -%}
pub async fn connect_database(dsn: &str, max_conns: impl Into<u32>) -> sqlx::Result<sqlx::PgPool> {
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(max_conns.into())
        .connect(dsn)
        .await
}
{%- endif %}
