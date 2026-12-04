use std::sync::Arc;

use crate::Config;

pub struct AppState {
    pub cfg: Config,
    pub pool: sqlx::PgPool,
}

impl AppState {
    pub fn new_arc(cfg: Config, pool: sqlx::PgPool) -> ArcAppState {
        Arc::new(Self { cfg, pool })
    }
}

pub type ArcAppState = Arc<AppState>;
