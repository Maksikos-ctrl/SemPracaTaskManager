# 📝 Task Manager - Rust Edition

A powerful task management application with Terminal User Interface (TUI) and REST API, written in Rust.

## 📸 Screenshots

### TUI Interface

![TUI Main Screen](images/tui-main.png)

### Task Details View

![Task Details](images/task-details.png)

### REST API Response

![API Response](images/api-response.png)

## 🚀 Quick Start

### Prerequisites

- **Rust:** 1.70 or higher
- **Cargo:** Comes with Rust installation

### Installation

1. **Install Rust** (if not installed):
```bash
   # Windows: Download from https://rustup.rs/
   # Linux/Mac:
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. **Clone/Download the project:**
```bash
   cd task-manager
```

3. **Build the project:**
```bash
   cargo build
```

4. **Run the application:**
```bash
   cargo run
```

## 💻 Usage

### TUI Mode (Default)

Launch the interactive terminal interface:
```bash
cargo run
# or
cargo run -- tui
```

#### Keyboard Controls

| Key | Action |
|-----|--------|
| `↑` / `↓` or `j` / `k` | Navigate tasks |
| `Space` | Toggle task status (Todo → In Progress → Done) |
| `A` | Add new task |
| `E` | Edit task title |
| `P` | Change priority |
| `O` | Show only overdue tasks |
| `Enter` | View task details |
| `D` | Delete selected task |
| `Q` | Quit application |

#### Priority Selection (when pressing P):
- `Tab` - Cycle through priorities (Low → Medium → High → Critical)
- `Enter` - Save selected priority
- `Esc` - Cancel

### API Server Mode

Start the REST API server:
```bash
cargo run -- server
```

Server runs on `http://localhost:3000`

#### Custom port:
```bash
cargo run -- server --port 8080
```

## 🌐 REST API Endpoints

### Tasks

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/tasks` | Get all tasks |
| `GET` | `/api/tasks/:id` | Get task by ID |
| `POST` | `/api/tasks` | Create new task |
| `PUT` | `/api/tasks/:id` | Update task |
| `DELETE` | `/api/tasks/:id` | Delete task |
| `PUT` | `/api/tasks/:id/status` | Update status |
| `PUT` | `/api/tasks/:id/priority` | Update priority |
| `PUT` | `/api/tasks/:id/deadline` | Update deadline |
| `PUT` | `/api/tasks/:id/tags` | Update tags |

### Filtering & Search

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/tasks?status=todo` | Filter by status |
| `GET` | `/api/tasks?priority=high` | Filter by priority |
| `GET` | `/api/tasks?tag=work` | Filter by tag |
| `GET` | `/api/tasks/search?q=text` | Search tasks |
| `GET` | `/api/tasks/overdue` | Get overdue tasks |
| `GET` | `/api/tasks/due-soon?days=7` | Tasks due in N days |

### Export & Import

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/export/json` | Export to JSON |
| `GET` | `/api/export/csv` | Export to CSV |
| `GET` | `/api/export/markdown` | Export to Markdown |
| `POST` | `/api/import/json` | Import from JSON |

### Statistics

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/stats` | Get task statistics |

## 📝 API Examples (curl)

### Create a task:
```bash
curl -X POST http://localhost:3000/api/tasks \
  -H "Content-Type: application/json" \
  -d '{"title":"My task","priority":"high","description":"Task description"}'
```

### Get all tasks:
```bash
curl http://localhost:3000/api/tasks
```

### Filter by status:
```bash
curl "http://localhost:3000/api/tasks?status=todo"
```

### Update status:
```bash
curl -X PUT http://localhost:3000/api/tasks/1/status \
  -H "Content-Type: application/json" \
  -d '{"status":"done"}'
```

### Delete task:
```bash
curl -X DELETE http://localhost:3000/api/tasks/1
```

### Export to CSV:
```bash
curl http://localhost:3000/api/export/csv > tasks.csv
```

### Get statistics:
```bash
curl http://localhost:3000/api/stats
```

## 🏗️ Project Structure
```
task-manager/
├── src/
│   ├── main.rs           # Entry point, CLI parsing
│   ├── models/           # Data models
│   │   ├── mod.rs
│   │   ├── task.rs       # Task, Priority, TaskStatus
│   │   └── filters.rs    # API filters
│   ├── db/               # Database layer
│   │   ├── mod.rs
│   │   ├── connection.rs # SQLite connection
│   │   └── queries.rs    # SQL queries
│   ├── api/              # REST API
│   │   ├── mod.rs
│   │   ├── state.rs      # App state
│   │   ├── routes.rs     # Route definitions
│   │   └── handlers.rs   # Request handlers
│   ├── cli/              # TUI interface
│   │   ├── mod.rs
│   │   └── app.rs        # TUI logic
│   └── services/         # Business logic
│       ├── mod.rs
│       ├── export.rs     # Export functions
│       └── import.rs     # Import functions
├── Cargo.toml            # Dependencies
├── tasks.db              # SQLite database (auto-created)
└── README.md

```



## 🔧 Technology Stack

| Component | Technology |
|-----------|-----------|
| Runtime | Tokio 1.35 |
| Web Framework | Axum 0.7 |
| Database | SQLite + SQLx 0.7 |
| TUI | Ratatui 0.28 + Crossterm 0.27 |
| Serialization | Serde |
| CLI | Clap 4.4 |
| Date/Time | Chrono 0.4 |

## ✨ Features

- ✅ Create, edit, delete tasks
- ✅ Priority levels (Low, Medium, High, Critical)
- ✅ Task statuses (Todo, In Progress, Done)
- ✅ Deadline management
- ✅ Overdue task notifications
- ✅ Tag-based categorization
- ✅ Search and filtering
- ✅ Statistics
- ✅ Export (JSON, CSV, Markdown)
- ✅ Import (JSON)
- ✅ Beautiful TUI interface
- ✅ Full REST API
- ✅ Async operations

## 🐛 Troubleshooting

**Database locked error:**
```bash
# Close all running instances
pkill task-manager  # Linux/Mac
taskkill /F /IM task-manager.exe  # Windows
```

**Port already in use:**
```bash
cargo run -- server --port 8080
```

**Compilation errors:**
```bash
cargo clean
cargo build
```

## 📄 License

MIT License

---

**Made with ❤️ and 🦀 Rust**