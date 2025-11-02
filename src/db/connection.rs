use sqlx::{sqlite::SqlitePoolOptions, SqlitePool, Result};

pub async fn create_pool() -> Result<SqlitePool> {
    // Создаём пул подключений с правильными настройками
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite:tasks.db?mode=rwc") // rwc = read, write, create
        .await?;
    
    // Создаём таблицу если её нет
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT,
            priority TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'todo',
            tags TEXT,
            deadline TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#,
    )
    .execute(&pool)
    .await?;

    println!("✅ Db is initialized!");

    Ok(pool)
}