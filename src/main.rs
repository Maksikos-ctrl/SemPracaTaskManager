mod models;
mod db;
mod api;
mod cli;
mod services;

use api::{create_router, AppState};
use db::create_pool;
use clap::{Parser, Subcommand};
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

#[derive(Parser)]
#[command(name = "task-manager")]
#[command(about = "A powerful task manager with TUI and REST API", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start REST API server
    Server {
        #[arg(short, long, default_value = "3000")]
        port: u16,
    },
    /// Start TUI interface (default)
    Tui,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let pool = create_pool().await?;

    match cli.command {
        Some(Commands::Server { port }) => {
            run_server(pool, port).await?;
        }
        Some(Commands::Tui) | None => {
            run_tui(pool).await?;
        }
    }

    Ok(())
}

async fn run_server(pool: sqlx::SqlitePool, port: u16) -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    
    println!("🚀 Starting Task Manager API Server...");
    
    let state = AppState::new(pool);
    let app = create_router(state);
    
    let addr = format!("127.0.0.1:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    
    println!("🌐 REST API running on http://{}", addr);
    println!("📖 Available endpoints:");
    println!("   GET    http://localhost:{}/api/tasks", port);
    println!("   POST   http://localhost:{}/api/tasks", port);
    println!("   GET    http://localhost:{}/api/tasks/:id", port);
    println!("   PUT    http://localhost:{}/api/tasks/:id/status", port);
    println!("   DELETE http://localhost:{}/api/tasks/:id", port);
    println!("   GET    http://localhost:{}/api/stats", port);
    println!("\n✅ Server ready!");

    axum::serve(listener, app).await?;
    Ok(())
}

async fn run_tui(pool: sqlx::SqlitePool) -> Result<(), Box<dyn std::error::Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app
    let mut app = cli::App::new(pool).await?;

    // Run app
    let res = run_app(&mut terminal, &mut app).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("Error: {:?}", err);
    }

    Ok(())
}

async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut cli::App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| cli::ui(f, app))?;

        if !cli::handle_events(app).await? {
            return Ok(());
        }
    }
}