use axum::Router;

use crate::ArcAppState;

pub fn new(state: ArcAppState) -> Router {
    Router::new().with_state(state)
}
