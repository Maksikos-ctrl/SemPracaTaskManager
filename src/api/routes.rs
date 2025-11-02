use crate::api::handlers;
use crate::api::state::AppState;
use axum::{
    routing::{delete, get, post, put},
    Router,
};

pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Health check
        .route("/health", get(|| async { "OK" }))
        
        // Tasks routes
        .route("/api/tasks", get(handlers::get_all_tasks))
        .route("/api/tasks", post(handlers::create_task))
        .route("/api/tasks/search", get(handlers::search_tasks))
        .route("/api/tasks/overdue", get(handlers::get_overdue_tasks))
        .route("/api/tasks/due-soon", get(handlers::get_tasks_due_soon))
        .route("/api/tasks/with-deadlines", get(handlers::get_tasks_with_deadlines))
        .route("/api/tasks/:id", get(handlers::get_task))
        .route("/api/tasks/:id", put(handlers::update_task))
        .route("/api/tasks/:id", delete(handlers::delete_task))
        .route("/api/tasks/:id/status", put(handlers::update_task_status))
        .route("/api/tasks/:id/priority", put(handlers::update_task_priority))
        .route("/api/tasks/:id/deadline", put(handlers::update_task_deadline))
        .route("/api/tasks/:id/tags", put(handlers::update_task_tags))
        
        // Export/Import routes
        .route("/api/export/json", get(handlers::export_json))
        .route("/api/export/csv", get(handlers::export_csv))
        .route("/api/export/markdown", get(handlers::export_markdown))
        .route("/api/import/json", post(handlers::import_json))
        
        // Stats route
        .route("/api/stats", get(handlers::get_stats))
        
        .with_state(state)
}