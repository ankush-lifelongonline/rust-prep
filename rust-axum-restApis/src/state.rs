use std::sync::{Arc, Mutex};

use crate::models::Task;

// Data shared by every request.
// Arc   = many owners can hold it at once (one per request).
// Mutex = only one request may change it at a time.
#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<Vec<Task>>>,
    pub next_id: Arc<Mutex<u32>>,
}

impl AppState {
    pub fn new() -> Self {
        let tasks = seed_tasks();
        let next_id = tasks.len() as u32 + 1;

        AppState {
            tasks: Arc::new(Mutex::new(tasks)),
            next_id: Arc::new(Mutex::new(next_id)),
        }
    }
}

fn seed_tasks() -> Vec<Task> {
    vec![
        Task { id: 1, title: "this is task 1".to_string(), done: false },
        Task { id: 2, title: "this is task 2".to_string(), done: false },
        Task { id: 3, title: "this is task 3".to_string(), done: false },
        Task { id: 4, title: "this is task 4".to_string(), done: false },
    ]
}
