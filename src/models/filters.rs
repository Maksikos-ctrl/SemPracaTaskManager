use serde::Deserialize;
use crate::models::{Priority, TaskStatus};

#[derive(Debug, Deserialize)]
pub struct TaskFilters {
    pub status: Option<String>,
    pub priority: Option<String>,
    pub tag: Option<String>,
}

impl TaskFilters {
    pub fn parse_status(&self) -> Option<TaskStatus> {
        self.status.as_ref().and_then(|s| TaskStatus::from_str(s).ok())
    }

    pub fn parse_priority(&self) -> Option<Priority> {
        self.priority.as_ref().and_then(|p| Priority::from_str(p).ok())
    }

    pub fn has_filters(&self) -> bool {
        self.status.is_some() || self.priority.is_some() || self.tag.is_some()
    }
}