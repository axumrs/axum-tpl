use std::sync::Arc;

use crate::Config;

pub struct AppState {
    pub cfg: Config,
    {% if use_db -%}
    pub pool: sqlx::PgPool,
    {%- endif %}
}

impl AppState {
    {% if use_db -%}
    pub fn new_arc(cfg: Config, pool: sqlx::PgPool) -> ArcAppState {
        Arc::new(Self { cfg, pool })
    }
    {%- else -%}
    pub fn new_arc(cfg: Config) -> ArcAppState {
        Arc::new(Self { cfg })
    }
    {%- endif %}
}

pub type ArcAppState = Arc<AppState>;
