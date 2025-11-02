use crate::models::Task;
use serde_json;
use std::error::Error;

// Импорт из JSON
pub fn import_from_json(json_str: &str) -> Result<Vec<Task>, Box<dyn Error>> {
    let tasks: Vec<Task> = serde_json::from_str(json_str)?;
    Ok(tasks)
}

// Валидация импортируемых задач
pub fn validate_tasks(tasks: &[Task]) -> Result<(), String> {
    for (i, task) in tasks.iter().enumerate() {
        if task.title.trim().is_empty() {
            return Err(format!("Task {} has empty title", i));
        }
    }
    Ok(())
}