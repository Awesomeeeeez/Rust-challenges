use crate::models::Task;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<Vec<Task>>>,
    pub next_id: Arc<Mutex<u32>>,
}

impl AppState {
    pub fn new() -> Self {
        let seed = vec![
            Task {id: 1, title: "Убраться дома".to_string(), done: false},
            Task {id: 2, title: "Помыть посуду".to_string(), done: false},
            Task {id: 3, title: "Почистить зубы".to_string(), done: false},
        ];

        Self {
            tasks: Arc::new(Mutex::new(seed)),
            next_id: Arc::new(Mutex::new(0)),
        }
    }
}