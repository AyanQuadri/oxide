use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, PartialEq, Deserialize)]
pub enum TaskStatus {
    Pending,
    Done,
    Delegated,
    Delayed,
    Deleted,
}

#[derive(Debug, Clone, Serialize, PartialEq, Deserialize)]
pub enum Priority {
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: i32,
    pub description: String,
    pub status: TaskStatus,
    pub priority: Option<Priority>,
}
