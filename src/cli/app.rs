use crate::db;
use crate::models::{Priority, Task, TaskStatus};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};
use sqlx::SqlitePool;
use std::io;

pub struct App {
    pub pool: SqlitePool,
    pub tasks: Vec<Task>,
    pub list_state: ListState,
    pub mode: AppMode,
    pub input: String,
    
    pub message: Option<String>,
    pub selected_priority: Priority,
    pub show_details: bool,
    pub show_overdue_only: bool,
}

#[derive(PartialEq)]
pub enum AppMode {
    Normal,
    AddTask,
    EditTask,
    EditPriority,
    ViewDetails,
}

// #[derive(PartialEq)]
// pub enum InputMode {
//     Title,
//     Description,
//     Priority,
// }

impl App {
    pub async fn new(pool: SqlitePool) -> Result<Self, sqlx::Error> {
        let tasks = db::get_all_tasks(&pool).await?;
        let mut list_state = ListState::default();
        if !tasks.is_empty() {
            list_state.select(Some(0));
        }

        Ok(Self {
            pool,
            tasks,
            list_state,
            mode: AppMode::Normal,
            input: String::new(),
            
            message: None,
            selected_priority: Priority::Medium,
            show_details: false,
            show_overdue_only: false,
        })
    }

    pub async fn refresh_tasks(&mut self) -> Result<(), sqlx::Error> {
        self.tasks = db::get_all_tasks(&self.pool).await?;
        if self.tasks.is_empty() {
            self.list_state.select(None);
        } else if self.list_state.selected().is_none() {
            self.list_state.select(Some(0));
        }
        Ok(())
    }

    pub fn next_task(&mut self) {
        if self.tasks.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => {
                if i >= self.tasks.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn previous_task(&mut self) {
        if self.tasks.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.tasks.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn selected_task(&self) -> Option<&Task> {
        self.list_state.selected().and_then(|i| self.tasks.get(i))
    }

    pub async fn toggle_status(&mut self) -> Result<(), sqlx::Error> {
        if let Some(task) = self.selected_task() {
            let new_status = match task.status {
                TaskStatus::Todo => TaskStatus::InProgress,
                TaskStatus::InProgress => TaskStatus::Done,
                TaskStatus::Done => TaskStatus::Todo,
            };
            db::update_task_status(&self.pool, task.id, new_status).await?;
            self.refresh_tasks().await?;
            self.message = Some("Status updated!".to_string());
        }
        Ok(())
    }

    pub async fn delete_selected(&mut self) -> Result<(), sqlx::Error> {
        if let Some(task) = self.selected_task() {
            let id = task.id;
            db::delete_task(&self.pool, id).await?;
            self.refresh_tasks().await?;
            self.message = Some("Task deleted!".to_string());
        }
        Ok(())
    }

    pub async fn add_task(&mut self, title: String, priority: Priority) -> Result<(), sqlx::Error> {
        db::create_task(&self.pool, title, None, priority, None, None).await?;
        self.refresh_tasks().await?;
        self.message = Some("Task created!".to_string());
        Ok(())
    }

    pub async fn update_task_title(&mut self, new_title: String) -> Result<(), sqlx::Error> {
        if let Some(task) = self.selected_task() {
            let id = task.id;
            db::update_task(
                &self.pool,
                id,
                Some(new_title),
                None,
                None,
                None,
                None,
                None,
            ).await?;
            self.refresh_tasks().await?;
            self.message = Some("Task updated!".to_string());
        }
        Ok(())
    }

    pub async fn update_priority(&mut self, priority: Priority) -> Result<(), sqlx::Error> {
        if let Some(task) = self.selected_task() {
            db::update_task_priority(&self.pool, task.id, priority).await?;
            self.refresh_tasks().await?;
            self.message = Some("Priority updated!".to_string());
        }
        Ok(())
    }

    pub fn cycle_priority(&mut self) {
        self.selected_priority = match self.selected_priority {
            Priority::Low => Priority::Medium,
            Priority::Medium => Priority::High,
            Priority::High => Priority::Critical,
            Priority::Critical => Priority::Low,
        };
    }

    pub fn toggle_details(&mut self) {
        self.show_details = !self.show_details;
    }

    

    // НОВАЯ функция
    pub async fn toggle_overdue_filter(&mut self) -> Result<(), sqlx::Error> {
        self.show_overdue_only = !self.show_overdue_only;
        
        if self.show_overdue_only {
            self.tasks = db::get_overdue_tasks(&self.pool).await?;
            self.message = Some(format!("Showing {} overdue tasks", self.tasks.len()));
        } else {
            self.tasks = db::get_all_tasks(&self.pool).await?;
            self.message = Some("Showing all tasks".to_string());
        }
        
        if !self.tasks.is_empty() {
            self.list_state.select(Some(0));
        } else {
            self.list_state.select(None);
        }
        
        Ok(())
    }

    // Проверка просрочена ли задача
    pub fn is_task_overdue(task: &Task) -> bool {
        if let Some(deadline) = task.deadline {
            deadline < chrono::Utc::now() && task.status != TaskStatus::Done
        } else {
            false
        }
    }
}

// Отрисовка UI
pub fn ui(f: &mut Frame, app: &mut App) {
    if app.show_details && app.selected_task().is_some() {
        render_details_view(f, app);
    } else {
        render_list_view(f, app);
    }
}

fn render_list_view(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Заголовок
            Constraint::Min(0),     // Список задач
            Constraint::Length(3),  // Помощь
            Constraint::Length(2),  // Сообщения
        ])
        .split(f.area());

    // Заголовок
    let title = Paragraph::new("📝 TASK MANAGER - Rust Edition")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // Список задач
    let tasks: Vec<ListItem> = app
        .tasks
        .iter()
        .map(|task| {
            let (icon, mut color) = match task.status {
                TaskStatus::Todo => ("⭕", Color::Yellow),
                TaskStatus::InProgress => ("🔄", Color::Blue),
                TaskStatus::Done => ("✅", Color::Green),
            };

            let priority_icon = match task.priority {
                Priority::Low => "🟢",
                Priority::Medium => "🟡",
                Priority::High => "🔴",
                Priority::Critical => "🔥",
            };

            // Если задача просрочена, меняем цвет на красный
            let is_overdue = App::is_task_overdue(task);
            if is_overdue {
                color = Color::Red;
            }

            let mut spans = vec![
                Span::raw(icon),
                Span::raw(" "),
                Span::raw(priority_icon),
                Span::raw(" "),
                Span::styled(
                    task.title.clone(),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
            ];

            // Показываем дедлайн если есть
            if let Some(deadline) = task.deadline {
                let deadline_str = if is_overdue {
                    format!(" ⚠️ OVERDUE: {}", deadline.format("%Y-%m-%d"))
                } else {
                    format!(" 📅 {}", deadline.format("%Y-%m-%d"))
                };
                spans.push(Span::styled(
                    deadline_str,
                    Style::default().fg(if is_overdue { Color::Red } else { Color::Gray }),
                ));
            }

            spans.push(Span::raw(format!(" (ID: {})", task.id)));

            let content = Line::from(spans);
            ListItem::new(content)
        })
        .collect();

    let tasks_list = List::new(tasks)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("Tasks ({})", app.tasks.len())),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    f.render_stateful_widget(tasks_list, chunks[1], &mut app.list_state);

    // Помощь
    let help_text = match app.mode {
       AppMode::Normal => {
            if app.show_overdue_only {
                "↑/↓: Navigate | O: All Tasks | Space: Status | A: Add | E: Edit | P: Priority | Enter: Details | D: Delete | Q: Quit"
            } else {
                "↑/↓: Navigate | O: Overdue | Space: Status | A: Add | E: Edit | P: Priority | Enter: Details | D: Delete | Q: Quit"
            }
        }
        AppMode::AddTask => "Type task title and press Enter | Esc: Cancel",
        AppMode::EditTask => "Type new title and press Enter | Esc: Cancel",
        AppMode::EditPriority => "Tab: Cycle priority | Enter: Save | Esc: Cancel",
        AppMode::ViewDetails => "Enter/Esc: Back to list",
    };

    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Gray))
        .block(Block::default().borders(Borders::ALL).title("Help"));
    f.render_widget(help, chunks[2]);

    // Сообщения
    if let Some(msg) = &app.message {
        let message = Paragraph::new(msg.as_str())
            .style(Style::default().fg(Color::Green));
        f.render_widget(message, chunks[3]);
    }

    // Попапы для ввода
    if app.mode == AppMode::AddTask || app.mode == AppMode::EditTask {
        let popup_area = centered_rect(60, 20, f.area());
        let title = if app.mode == AppMode::AddTask {
            "Add New Task"
        } else {
            "Edit Task Title"
        };
        
        let input_block = Block::default()
            .borders(Borders::ALL)
            .title(title)
            .style(Style::default().bg(Color::Black));

        let input = Paragraph::new(app.input.as_str())
            .block(input_block)
            .style(Style::default().fg(Color::Yellow));

        f.render_widget(input, popup_area);
    }

    // Попап выбора приоритета
    if app.mode == AppMode::EditPriority {
        let popup_area = centered_rect(40, 30, f.area());
        
        let priority_text = format!(
            "Selected Priority: {}\n\n\
            🟢 Low\n\
            🟡 Medium\n\
            🔴 High\n\
            🔥 Critical\n\n\
            Current: {}",
            match app.selected_priority {
                Priority::Low => "🟢 Low",
                Priority::Medium => "🟡 Medium",
                Priority::High => "🔴 High",
                Priority::Critical => "🔥 Critical",
            },
            match app.selected_priority {
                Priority::Low => "Low",
                Priority::Medium => "Medium",
                Priority::High => "High",
                Priority::Critical => "Critical",
            }
        );

        let priority_block = Block::default()
            .borders(Borders::ALL)
            .title("Select Priority")
            .style(Style::default().bg(Color::Black));

        let priority_widget = Paragraph::new(priority_text)
            .block(priority_block)
            .style(Style::default().fg(Color::Cyan));

        f.render_widget(priority_widget, popup_area);
    }
}

fn render_details_view(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(f.area());

    // Заголовок
    let title = Paragraph::new("📝 Task Details")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // Детали задачи
    if let Some(task) = app.selected_task() {
        let status_color = match task.status {
            TaskStatus::Todo => Color::Yellow,
            TaskStatus::InProgress => Color::Blue,
            TaskStatus::Done => Color::Green,
        };

        let priority_icon = match task.priority {
            Priority::Low => "🟢",
            Priority::Medium => "🟡",
            Priority::High => "🔴",
            Priority::Critical => "🔥",
        };

        let details_text = format!(
            "ID: {}\n\n\
            Title: {}\n\n\
            Description: {}\n\n\
            Status: {:?}\n\
            Priority: {} {:?}\n\n\
            Tags: {}\n\
            Deadline: {}\n\n\
            Created: {}\n\
            Updated: {}",
            task.id,
            task.title,
            task.description.as_ref().unwrap_or(&"No description".to_string()),
            task.status,
            priority_icon,
            task.priority,
            task.tags.as_ref().unwrap_or(&"None".to_string()),
            task.deadline.as_ref().map(|d| d.to_string()).unwrap_or("None".to_string()),
            task.created_at.format("%Y-%m-%d %H:%M"),
            task.updated_at.format("%Y-%m-%d %H:%M"),
        );

        let details = Paragraph::new(details_text)
            .style(Style::default().fg(status_color))
            .block(Block::default().borders(Borders::ALL).title("Details"))
            .wrap(Wrap { trim: true });

        f.render_widget(details, chunks[1]);
    }

    // Помощь
    let help = Paragraph::new("Enter/Esc: Back to list")
        .style(Style::default().fg(Color::Gray))
        .block(Block::default().borders(Borders::ALL).title("Help"));
    f.render_widget(help, chunks[2]);
}

// Вспомогательная функция для центрирования попапа
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

// Обработка событий
pub async fn handle_events(app: &mut App) -> io::Result<bool> {
    if event::poll(std::time::Duration::from_millis(100))? {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                return handle_key_event(app, key).await;
            }
        }
    }
    Ok(true)
}

async fn handle_key_event(app: &mut App, key: KeyEvent) -> io::Result<bool> {
    app.message = None;

    match app.mode {
        AppMode::Normal => match key.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => return Ok(false),
            KeyCode::Down | KeyCode::Char('j') => app.next_task(),
            KeyCode::Up | KeyCode::Char('k') => app.previous_task(),
            KeyCode::Char(' ') => {
                if let Err(e) = app.toggle_status().await {
                    app.message = Some(format!("Error: {}", e));
                }
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                app.mode = AppMode::AddTask;
                app.input.clear();
            }
            KeyCode::Char('e') | KeyCode::Char('E') => {
                if let Some(task) = app.selected_task() {
                    app.input = task.title.clone();
                    app.mode = AppMode::EditTask;
                }
            }
            KeyCode::Char('p') | KeyCode::Char('P') => {
                if let Some(task) = app.selected_task() {
                    app.selected_priority = task.priority.clone();
                    app.mode = AppMode::EditPriority;
                }
            }
            KeyCode::Enter => {
                app.toggle_details();
            }
            KeyCode::Char('d') | KeyCode::Char('D') => {
                if let Err(e) = app.delete_selected().await {
                    app.message = Some(format!("Error: {}", e));
                }
            }
            KeyCode::Char('o') | KeyCode::Char('O') => {
                if let Err(e) = app.toggle_overdue_filter().await {
                    app.message = Some(format!("Error: {}", e));
                }
            }
            _ => {}
        },
        AppMode::AddTask => match key.code {
            KeyCode::Enter => {
                if !app.input.is_empty() {
                    let title = app.input.clone();
                    if let Err(e) = app.add_task(title, Priority::Medium).await {
                        app.message = Some(format!("Error: {}", e));
                    }
                    app.input.clear();
                    app.mode = AppMode::Normal;
                }
            }
            KeyCode::Esc => {
                app.mode = AppMode::Normal;
                app.input.clear();
            }
            KeyCode::Char(c) => {
                app.input.push(c);
            }
            KeyCode::Backspace => {
                app.input.pop();
            }
            _ => {}
        },
        AppMode::EditTask => match key.code {
            KeyCode::Enter => {
                if !app.input.is_empty() {
                    let new_title = app.input.clone();
                    if let Err(e) = app.update_task_title(new_title).await {
                        app.message = Some(format!("Error: {}", e));
                    }
                    app.input.clear();
                    app.mode = AppMode::Normal;
                }
            }
            KeyCode::Esc => {
                app.mode = AppMode::Normal;
                app.input.clear();
            }
            KeyCode::Char(c) => {
                app.input.push(c);
            }
            KeyCode::Backspace => {
                app.input.pop();
            }
            _ => {}
        },
        AppMode::EditPriority => match key.code {
            KeyCode::Tab => {
                app.cycle_priority();
            }
            KeyCode::Enter => {
                if let Err(e) = app.update_priority(app.selected_priority.clone()).await {
                    app.message = Some(format!("Error: {}", e));
                }
                app.mode = AppMode::Normal;
            }
            KeyCode::Esc => {
                app.mode = AppMode::Normal;
            }
            _ => {}
        },
        AppMode::ViewDetails => match key.code {
            KeyCode::Enter | KeyCode::Esc => {
                app.toggle_details();
            }
            _ => {}
        },
    }

    Ok(true)
}