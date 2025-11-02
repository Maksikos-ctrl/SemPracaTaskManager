use crate::models::{Task, Priority, TaskStatus};
use chrono::{DateTime, Utc, Duration}; 
use sqlx::{Result, SqlitePool, Row};

// Вспомогательная структура для чтения из БД
#[derive(sqlx::FromRow)]
struct TaskRow {
    id: i64,
    title: String,
    description: Option<String>,
    priority: String,
    status: String,
    tags: Option<String>,
    deadline: Option<String>,
    created_at: String,
    updated_at: String,
}

impl TaskRow {
    fn into_task(self) -> Result<Task> {
        use chrono::DateTime;
        
        Ok(Task {
            id: self.id,
            title: self.title,
            description: self.description,
            priority: Priority::from_str(&self.priority)
                .map_err(|e| sqlx::Error::Decode(Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, e))))?,
            status: TaskStatus::from_str(&self.status)
                .map_err(|e| sqlx::Error::Decode(Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, e))))?,
            tags: self.tags,
            deadline: self.deadline.as_ref().and_then(|s| DateTime::parse_from_rfc3339(s).ok().map(|dt| dt.with_timezone(&Utc))),
            created_at: DateTime::parse_from_rfc3339(&self.created_at)
                .map_err(|e| sqlx::Error::Decode(Box::new(e)))?
                .with_timezone(&Utc),
            updated_at: DateTime::parse_from_rfc3339(&self.updated_at)
                .map_err(|e| sqlx::Error::Decode(Box::new(e)))?
                .with_timezone(&Utc),
        })
    }
}

pub async fn get_all_tasks(pool: &SqlitePool) -> Result<Vec<Task>> {
    let rows = sqlx::query_as::<_, TaskRow>(
        "SELECT * FROM tasks ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await?;
    
    let tasks: Result<Vec<Task>> = rows.into_iter()
        .map(|row| row.into_task())
        .collect();
    
    tasks
}

pub async fn get_task_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Task>> {
    let row = sqlx::query_as::<_, TaskRow>(
        "SELECT * FROM tasks WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    
    match row {
        Some(r) => Ok(Some(r.into_task()?)),
        None => Ok(None),
    }
}

pub async fn create_task(
    pool: &SqlitePool,
    title: String,
    description: Option<String>,
    priority: Priority,
    tags: Option<String>,
    deadline: Option<String>,
) -> Result<Task> {
    let now = Utc::now();
    
    let result = sqlx::query(
        r#"
        INSERT INTO tasks (title, description, priority, status, tags, deadline, created_at, updated_at)
        VALUES (?, ?, ?, 'todo', ?, ?, ?, ?)
        "#
    )
    .bind(&title)
    .bind(&description)
    .bind(priority.as_str())
    .bind(&tags)
    .bind(&deadline)
    .bind(now.to_rfc3339())
    .bind(now.to_rfc3339())
    .execute(pool)
    .await?;
    
    let id = result.last_insert_rowid();
    
    get_task_by_id(pool, id).await?.ok_or_else(|| {
        sqlx::Error::RowNotFound
    })
}

pub async fn update_task_status(
    pool: &SqlitePool,
    id: i64,
    status: TaskStatus,
) -> Result<()> {
    let now = Utc::now();
    
    sqlx::query(
        "UPDATE tasks SET status = ?, updated_at = ? WHERE id = ?"
    )
    .bind(status.as_str())
    .bind(now.to_rfc3339())
    .bind(id)
    .execute(pool)
    .await?;
    
    Ok(())
}

pub async fn delete_task(pool: &SqlitePool, id: i64) -> Result<()> {
    sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    
    Ok(())
}


pub async fn get_tasks_filtered(
    pool: &SqlitePool,
    status: Option<TaskStatus>,
    priority: Option<Priority>,
    tag: Option<String>,
) -> Result<Vec<Task>> {
    let mut query = String::from("SELECT * FROM tasks WHERE 1=1");
    let mut conditions = Vec::new();

    if let Some(s) = status {
        conditions.push(format!("status = '{}'", s.as_str()));
    }

    if let Some(p) = priority {
        conditions.push(format!("priority = '{}'", p.as_str()));
    }

    if let Some(t) = tag {
        conditions.push(format!("tags LIKE '%{}%'", t));
    }

    if !conditions.is_empty() {
        query.push_str(" AND ");
        query.push_str(&conditions.join(" AND "));
    }

    query.push_str(" ORDER BY created_at DESC");

    let rows = sqlx::query_as::<_, TaskRow>(&query)
        .fetch_all(pool)
        .await?;

    let tasks: Result<Vec<Task>> = rows.into_iter()
        .map(|row| row.into_task())
        .collect();

    tasks
}


pub async fn search_tasks(
    pool: &SqlitePool,
    search_term: &str,
) -> Result<Vec<Task>> {
    let pattern = format!("%{}%", search_term);
    
    let rows = sqlx::query_as::<_, TaskRow>(
        "SELECT * FROM tasks WHERE title LIKE ? OR description LIKE ? ORDER BY created_at DESC"
    )
    .bind(&pattern)
    .bind(&pattern)
    .fetch_all(pool)
    .await?;

    let tasks: Result<Vec<Task>> = rows.into_iter()
        .map(|row| row.into_task())
        .collect();

    tasks
}

pub async fn get_tasks_by_status(
    pool: &SqlitePool,
    status: TaskStatus,
) -> Result<Vec<Task>> {
    let rows = sqlx::query_as::<_, TaskRow>(
        "SELECT * FROM tasks WHERE status = ? ORDER BY created_at DESC"
    )
    .bind(status.as_str())
    .fetch_all(pool)
    .await?;

    let tasks: Result<Vec<Task>> = rows.into_iter()
        .map(|row| row.into_task())
        .collect();

    tasks
}

pub async fn get_tasks_by_priority(
    pool: &SqlitePool,
    priority: Priority,
) -> Result<Vec<Task>> {
    let rows = sqlx::query_as::<_, TaskRow>(
        "SELECT * FROM tasks WHERE priority = ? ORDER BY created_at DESC"
    )
    .bind(priority.as_str())
    .fetch_all(pool)
    .await?;

    let tasks: Result<Vec<Task>> = rows.into_iter()
        .map(|row| row.into_task())
        .collect();

    tasks
}

pub async fn update_task(
    pool: &SqlitePool,
    id: i64,
    title: Option<String>,
    description: Option<String>,
    priority: Option<Priority>,
    status: Option<TaskStatus>,
    tags: Option<String>,
    deadline: Option<String>,
) -> Result<Task> {
    let now = Utc::now();
    
    // Получаем текущую задачу
    let current_task = get_task_by_id(pool, id).await?
        .ok_or(sqlx::Error::RowNotFound)?;
    
    // Используем новые значения или оставляем старые
    let new_title = title.unwrap_or(current_task.title);
    let new_description = description.or(current_task.description);
    let new_priority = priority.unwrap_or(current_task.priority);
    let new_status = status.unwrap_or(current_task.status);
    let new_tags = tags.or(current_task.tags);
    let new_deadline = deadline.or(current_task.deadline.map(|d| d.to_rfc3339()));
    
    sqlx::query(
        r#"
        UPDATE tasks 
        SET title = ?, description = ?, priority = ?, status = ?, 
            tags = ?, deadline = ?, updated_at = ?
        WHERE id = ?
        "#
    )
    .bind(&new_title)
    .bind(&new_description)
    .bind(new_priority.as_str())
    .bind(new_status.as_str())
    .bind(&new_tags)
    .bind(&new_deadline)
    .bind(now.to_rfc3339())
    .bind(id)
    .execute(pool)
    .await?;
    
    // Возвращаем обновлённую задачу
    get_task_by_id(pool, id).await?.ok_or(sqlx::Error::RowNotFound)
}

// Обновление приоритета
pub async fn update_task_priority(
    pool: &SqlitePool,
    id: i64,
    priority: Priority,
) -> Result<()> {
    let now = Utc::now();
    
    sqlx::query(
        "UPDATE tasks SET priority = ?, updated_at = ? WHERE id = ?"
    )
    .bind(priority.as_str())
    .bind(now.to_rfc3339())
    .bind(id)
    .execute(pool)
    .await?;
    
    Ok(())
}

// Обновление дедлайна
pub async fn update_task_deadline(
    pool: &SqlitePool,
    id: i64,
    deadline: Option<String>,
) -> Result<()> {
    let now = Utc::now();
    
    sqlx::query(
        "UPDATE tasks SET deadline = ?, updated_at = ? WHERE id = ?"
    )
    .bind(&deadline)
    .bind(now.to_rfc3339())
    .bind(id)
    .execute(pool)
    .await?;
    
    Ok(())
}

// Добавление/обновление тегов
pub async fn update_task_tags(
    pool: &SqlitePool,
    id: i64,
    tags: Option<String>,
) -> Result<()> {
    let now = Utc::now();
    
    sqlx::query(
        "UPDATE tasks SET tags = ?, updated_at = ? WHERE id = ?"
    )
    .bind(&tags)
    .bind(now.to_rfc3339())
    .bind(id)
    .execute(pool)
    .await?;
    
    Ok(())
}

// Получить просроченные задачи
pub async fn get_overdue_tasks(pool: &SqlitePool) -> Result<Vec<Task>> {
    let now = Utc::now().to_rfc3339();
    
    let rows = sqlx::query_as::<_, TaskRow>(
        "SELECT * FROM tasks WHERE deadline IS NOT NULL AND deadline < ? AND status != 'done' ORDER BY deadline ASC"
    )
    .bind(&now)
    .fetch_all(pool)
    .await?;

    let tasks: Result<Vec<Task>> = rows.into_iter()
        .map(|row| row.into_task())
        .collect();

    tasks
}


// Получить задачи с дедлайном в ближайшие N дней
pub async fn get_tasks_due_soon(pool: &SqlitePool, days: i64) -> Result<Vec<Task>> {
    let now = Utc::now();
    let future = (now + Duration::days(days)).to_rfc3339();
    let now_str = now.to_rfc3339();
    
    let rows = sqlx::query_as::<_, TaskRow>(
        "SELECT * FROM tasks WHERE deadline IS NOT NULL AND deadline BETWEEN ? AND ? AND status != 'done' ORDER BY deadline ASC"
    )
    .bind(&now_str)
    .bind(&future)
    .fetch_all(pool)
    .await?;

    let tasks: Result<Vec<Task>> = rows.into_iter()
        .map(|row| row.into_task())
        .collect();

    tasks
}

// Получить все задачи с дедлайнами
pub async fn get_tasks_with_deadlines(pool: &SqlitePool) -> Result<Vec<Task>> {
    let rows = sqlx::query_as::<_, TaskRow>(
        "SELECT * FROM tasks WHERE deadline IS NOT NULL ORDER BY deadline ASC"
    )
    .fetch_all(pool)
    .await?;

    let tasks: Result<Vec<Task>> = rows.into_iter()
        .map(|row| row.into_task())
        .collect();

    tasks
}