use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaskState {
    Todo,
    Done,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub title: String,
    pub state: TaskState,
}

impl Task {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            state: TaskState::Todo,
        }
    }

    pub fn toggle(&mut self) {
        self.state = match self.state {
            TaskState::Todo => TaskState::Done,
            TaskState::Done => TaskState::Todo,
        };
    }
}
