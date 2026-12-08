use serde::{Deserialize, Serialize};

// A single task. `Serialize` lets axum send it as JSON,
// `Clone` lets us copy it out of the shared list.
#[derive(Serialize, Clone)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

// Body for POST /tasks: {"title": "..."}
#[derive(Deserialize)]
pub struct CreateTask {
    pub title: String,
}

// Body for PATCH /tasks/{id}. Every field is optional,
// so the client sends only what it wants to change.
#[derive(Deserialize)]
pub struct UpdateTask {
    pub title: Option<String>,
    pub done: Option<bool>,
}
