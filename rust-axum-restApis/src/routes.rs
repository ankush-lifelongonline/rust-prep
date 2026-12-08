use axum::{routing::get, Router};

use crate::handlers::{health, task};
use crate::state::AppState;

// Maps each URL + HTTP method to the function that handles it.
pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(health::root))
        .route("/health", get(health::health))
        .route("/tasks", get(task::list).post(task::create))
        .route(
            "/tasks/{id}",
            get(task::get_one).patch(task::update).delete(task::delete),
        )
        .with_state(state)
}
