use crate::models::Task;
use serde_json;
use std::error::Error;

// Экспорт в JSON
pub fn export_to_json(tasks: &[Task]) -> Result<String, Box<dyn Error>> {
    let json = serde_json::to_string_pretty(tasks)?;
    Ok(json)
}

// Экспорт в CSV
pub fn export_to_csv(tasks: &[Task]) -> Result<String, Box<dyn Error>> {
    let mut csv = String::from("id,title,description,priority,status,tags,deadline,created_at,updated_at\n");
    
    for task in tasks {
        let description = task.description.as_ref()
            .map(|d| d.replace(',', ";").replace('\n', " "))
            .unwrap_or_default();
        
        let tags = task.tags.as_ref()
            .map(|t| t.replace(',', ";"))
            .unwrap_or_default();
        
        let deadline = task.deadline.as_ref()
            .map(|d| d.to_rfc3339())
            .unwrap_or_default();
        
        csv.push_str(&format!(
            "{},{},{},{:?},{:?},{},{},{},{}\n",
            task.id,
            task.title.replace(',', ";"),
            description,
            task.priority,
            task.status,
            tags,
            deadline,
            task.created_at.to_rfc3339(),
            task.updated_at.to_rfc3339()
        ));
    }
    
    Ok(csv)
}

// Экспорт в Markdown
pub fn export_to_markdown(tasks: &[Task]) -> Result<String, Box<dyn Error>> {
    let mut md = String::from("# Task List\n\n");
    
    for task in tasks {
        let status_icon = match task.status {
            crate::models::TaskStatus::Todo => "⭕",
            crate::models::TaskStatus::InProgress => "🔄",
            crate::models::TaskStatus::Done => "✅",
        };
        
        let priority_icon = match task.priority {
            crate::models::Priority::Low => "🟢",
            crate::models::Priority::Medium => "🟡",
            crate::models::Priority::High => "🔴",
            crate::models::Priority::Critical => "🔥",
        };
        
        md.push_str(&format!("## {} {} {}\n\n", status_icon, priority_icon, task.title));
        
        if let Some(desc) = &task.description {
            md.push_str(&format!("**Description:** {}\n\n", desc));
        }
        
        md.push_str(&format!("- **Status:** {:?}\n", task.status));
        md.push_str(&format!("- **Priority:** {:?}\n", task.priority));
        
        if let Some(tags) = &task.tags {
            md.push_str(&format!("- **Tags:** {}\n", tags));
        }
        
        if let Some(deadline) = &task.deadline {
            md.push_str(&format!("- **Deadline:** {}\n", deadline.format("%Y-%m-%d %H:%M")));
        }
        
        md.push_str(&format!("- **Created:** {}\n", task.created_at.format("%Y-%m-%d %H:%M")));
        md.push_str("\n---\n\n");
    }
    
    Ok(md)
}