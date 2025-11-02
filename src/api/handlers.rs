use crate::db;
use crate::models::{CreateTask, Priority, TaskStatus, UpdateTask, TaskFilters};
use crate::api::state::AppState;
use crate::services::{export_to_json, export_to_csv, export_to_markdown, import_from_json, validate_tasks}; 
use axum::{
    extract::{Path, State, Query},
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};

// GET /api/tasks - получить все задачи (с фильтрами)
pub async fn get_all_tasks(
    State(state): State<AppState>,
    Query(filters): Query<TaskFilters>,
) -> Result<Json<Value>, StatusCode> {
    let tasks = if filters.has_filters() {
        // Клонируем tag для передачи в функцию
        db::get_tasks_filtered(
            &state.pool,
            filters.parse_status(),
            filters.parse_priority(),
            filters.tag.clone(), // Клонируем здесь
        )
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    } else {
        db::get_all_tasks(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    };

    Ok(Json(json!({
        "success": true,
        "data": tasks,
        "count": tasks.len(),
        "filters": {
            "status": filters.status,
            "priority": filters.priority,
            "tag": filters.tag,
        }
    })))
}

// GET /api/tasks/search?q=term - поиск задач
pub async fn search_tasks(
    State(state): State<AppState>,
    Query(params): Query<Value>,
) -> Result<Json<Value>, StatusCode> {
    let search_term = params["q"]
        .as_str()
        .ok_or(StatusCode::BAD_REQUEST)?;

    let tasks = db::search_tasks(&state.pool, search_term)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "data": tasks,
        "count": tasks.len(),
        "query": search_term
    })))
}

// GET /api/tasks/:id - получить задачу по ID
pub async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, StatusCode> {
    let task = db::get_task_by_id(&state.pool, id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match task {
        Some(t) => Ok(Json(json!({
            "success": true,
            "data": t
        }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

// POST /api/tasks - создать задачу
pub async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<Json<Value>, StatusCode> {
    let tags = payload.tags.map(|t| serde_json::to_string(&t).unwrap());
    let deadline = payload.deadline.map(|d| d.to_rfc3339());

    let task = db::create_task(
        &state.pool,
        payload.title,
        payload.description,
        payload.priority,
        tags,
        deadline,
    )
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "data": task,
        "message": "Task created successfully"
    })))
}

// PUT /api/tasks/:id/status - обновить статус задачи
pub async fn update_task_status(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    let status_str = payload["status"]
        .as_str()
        .ok_or(StatusCode::BAD_REQUEST)?;

    let status = TaskStatus::from_str(status_str)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    db::update_task_status(&state.pool, id, status)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "message": "Task status updated"
 c   as sda   })))
}

// DELETE /api/tasks/:id - удалить задачу
pub async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, StatusCode> {
    db::delete_task(&state.pool, id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "message": "Task deleted"
    })))
}

// GET /api/stats - статистика
pub async fn get_stats(
    State(state): State<AppState>,
) -> Result<Json<Value>, StatusCode> {
    let tasks = db::get_all_tasks(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total = tasks.len();
    let todo = tasks.iter().filter(|t| t.status == TaskStatus::Todo).count();
    let in_progress = tasks.iter().filter(|t| t.status == TaskStatus::InProgress).count();
    let done = tasks.iter().filter(|t| t.status == TaskStatus::Done).count();

    let low = tasks.iter().filter(|t| t.priority == Priority::Low).count();
    let medium = tasks.iter().filter(|t| t.priority == Priority::Medium).count();
    let high = tasks.iter().filter(|t| t.priority == Priority::High).count();
    let critical = tasks.iter().filter(|t| t.priority == Priority::Critical).count();

    Ok(Json(json!({
        "success": true,
        "stats": {
            "total": total,
            "by_status": {
                "todo": todo,
                "in_progress": in_progress,
                "done": done
            },
            "by_priority": {
                "low": low,
                "medium": medium,
                "high": high,
                "critical": critical
            }
        }
    })))
}


// PUT /api/tasks/:id - полное обновление задачи
pub async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Value>, StatusCode> {
    let tags = payload.tags.map(|t| serde_json::to_string(&t).unwrap());
    let deadline = payload.deadline.map(|d| d.to_rfc3339());
    
    let task = db::update_task(
        &state.pool,
        id,
        payload.title,
        payload.description,
        payload.priority,
        payload.status,
        tags,
        deadline,
    )
    .await
    .map_err(|e| {
        if matches!(e, sqlx::Error::RowNotFound) {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    })?;
    
    Ok(Json(json!({
        "success": true,
        "data": task,
        "message": "Task updated successfully"
    })))
}


// PUT /api/tasks/:id/priority - обновить только приоритет
pub async fn update_task_priority(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    let priority_str = payload["priority"]
        .as_str()
        .ok_or(StatusCode::BAD_REQUEST)?;
    
    let priority = Priority::from_str(priority_str)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    db::update_task_priority(&state.pool, id, priority)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "message": "Priority updated"
    })))
}


// PUT /api/tasks/:id/deadline - обновить дедлайн
pub async fn update_task_deadline(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    let deadline = payload["deadline"]
        .as_str()
        .map(|s| s.to_string());
    
    db::update_task_deadline(&state.pool, id, deadline)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "message": "Deadline updated"
    })))
}

// PUT /api/tasks/:id/tags - обновить теги
pub async fn update_task_tags(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    let tags = payload["tags"]
        .as_array()
        .map(|arr| {
            serde_json::to_string(arr).unwrap()
        });
    
    db::update_task_tags(&state.pool, id, tags)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "message": "Tags updated"
    })))
}


// GET /api/tasks/overdue - получить просроченные задачи
pub async fn get_overdue_tasks(
    State(state): State<AppState>,
) -> Result<Json<Value>, StatusCode> {
    let tasks = db::get_overdue_tasks(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "data": tasks,
        "count": tasks.len(),
        "message": format!("{} overdue tasks", tasks.len())
    })))
}

// GET /api/tasks/due-soon?days=7 - задачи с дедлайном в ближайшие N дней
pub async fn get_tasks_due_soon(
    State(state): State<AppState>,
    Query(params): Query<Value>,
) -> Result<Json<Value>, StatusCode> {
    let days = params["days"]
        .as_i64()
        .unwrap_or(7);

    let tasks = db::get_tasks_due_soon(&state.pool, days)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "data": tasks,
        "count": tasks.len(),
        "days": days,
        "message": format!("{} tasks due in {} days", tasks.len(), days)
    })))
}

// GET /api/tasks/with-deadlines - все задачи с дедлайнами
pub async fn get_tasks_with_deadlines(
    State(state): State<AppState>,
) -> Result<Json<Value>, StatusCode> {
    let tasks = db::get_tasks_with_deadlines(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "data": tasks,
        "count": tasks.len()
    })))
}

// GET /api/export/json - экспорт в JSON
pub async fn export_json(
    State(state): State<AppState>,
) -> Result<Json<Value>, StatusCode> {
    let tasks = db::get_all_tasks(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let json_str = export_to_json(&tasks)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "format": "json",
        "data": json_str
    })))
}

// GET /api/export/csv - экспорт в CSV
pub async fn export_csv(
    State(state): State<AppState>,
) -> Result<String, StatusCode> {
    let tasks = db::get_all_tasks(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let csv_str = export_to_csv(&tasks)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(csv_str)
}

// GET /api/export/markdown - экспорт в Markdown
pub async fn export_markdown(
    State(state): State<AppState>,
) -> Result<String, StatusCode> {
    let tasks = db::get_all_tasks(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let md_str = export_to_markdown(&tasks)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(md_str)
}

// POST /api/import/json - импорт из JSON
pub async fn import_json(
    State(state): State<AppState>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    let json_str = payload["data"]
        .as_str()
        .ok_or(StatusCode::BAD_REQUEST)?;

    let tasks = import_from_json(json_str)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    validate_tasks(&tasks)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let mut imported_count = 0;
    for task in tasks {
        let tags = task.tags.clone();
        let deadline = task.deadline.map(|d| d.to_rfc3339());
        
        if db::create_task(
            &state.pool,
            task.title,
            task.description,
            task.priority,
            tags,
            deadline,
        ).await.is_ok() {
            imported_count += 1;
        }
    }

    Ok(Json(json!({
        "success": true,
        "imported": imported_count,
        "message": format!("Imported {} tasks", imported_count)
    })))
}


