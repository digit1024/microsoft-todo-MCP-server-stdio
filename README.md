# Microsoft Todo MCP Server

An MCP (Model Context Protocol) server wrapper for the Microsoft Todo application CLI.

## Overview

This MCP server provides a bridge between MCP clients and the Microsoft Todo command-line tool (`ms-todo-app`). It executes shell commands with JSON formatting to manage tasks and lists.

## Features

- **List Lists**: Get all Microsoft Todo lists (with optional virtual lists)
- **List Tasks**: Query tasks in a list with filtering options
- **Get Task**: Retrieve detailed information about a specific task
- **Create Task**: Create new tasks with optional due dates, reminders, and notes
- **Update Task**: Modify existing tasks
- **Delete Task**: Remove tasks permanently

## Requirements

- Rust toolchain
- Microsoft Todo CLI application (`ms-todo-app`)

## Configuration

**Required:** The path to the `ms-todo-app` binary must be configured via the `MS_TODO_BINARY` environment variable.

### Setting the Environment Variable

**For current session:**
```bash
export MS_TODO_BINARY=/path/to/ms-todo-app
```

**Permanent (add to your shell profile):**
```bash
# For zsh (default on Pop OS)
echo 'export MS_TODO_BINARY=/path/to/ms-todo-app' >> ~/.zshrc
source ~/.zshrc

# For bash
echo 'export MS_TODO_BINARY=/path/to/ms-todo-app' >> ~/.bashrc
source ~/.bashrc
```

**Example:**
```bash
export MS_TODO_BINARY=/home/digit1024/proj/msToDO/target/release/ms-todo-app
```

The server will fail to start if `MS_TODO_BINARY` is not set or points to a non-existent file.

## Building

```bash
cargo build --release
```

## Testing

The project includes comprehensive unit tests and optional integration tests.

### Run All Unit Tests

```bash
cargo test
```

### Run Only Unit Tests (Library)

```bash
cargo test --lib
```

### Run Integration Tests

Integration tests require the `ms-todo-app` binary to be available and may modify your Todo data. They are ignored by default:

```bash
# Run integration tests (requires ms-todo-app binary)
cargo test -- --ignored
```

**Note:** Integration tests will skip automatically if the binary is not found, but if the binary exists, they will make real API calls to Microsoft Todo.

## Usage

The server communicates via stdio using the MCP protocol. It can be used with MCP-compatible clients.

### Example MCP Client Configuration

For use with MCP clients, configure the server path and ensure `MS_TODO_BINARY` is set:

```json
{
  "mcpServers": {
    "todo": {
      "command": "/path/to/todomcp/target/release/todo-mcp-server",
      "env": {
        "MS_TODO_BINARY": "/path/to/ms-todo-app"
      }
    }
  }
}
```

**Note:** Some MCP clients support environment variable configuration. Make sure `MS_TODO_BINARY` is set either in your shell environment or in the MCP client configuration.

## Tools

### `list_lists`
List all Microsoft Todo lists.

**Parameters:**
- `include_virtual` (optional, boolean): Include virtual lists like "My Day" and "Planned"

### `list_tasks`
List tasks in a specific list.

**Parameters:**
- `list_id` (required, string): The ID of the list
- `filter` (optional, string): Filter tasks by substring in title
- `today` (optional, boolean): Show only tasks due or reminded today
- `include_finished` (optional, boolean): Include completed tasks

### `get_task`
Get detailed information about a task.

**Parameters:**
- `task_id` (required, string): The ID of the task

### `create_task`
Create a new task.

**Parameters:**
- `list_id` (required, string): The ID of the list
- `title` (required, string): Task title
- `due_date` (optional, string): Due date in YYYY-MM-DD format
- `reminder` (optional, string): Reminder in YYYY-MM-DDTHH:MM:SSZ format
- `note` (optional, string): Task notes

### `update_task`
Update an existing task.

**Parameters:**
- `task_id` (required, string): The ID of the task
- `title` (optional, string): New title
- `due_date` (optional, string): New due date in YYYY-MM-DD format
- `reminder` (optional, string): New reminder in YYYY-MM-DDTHH:MM:SSZ format
- `note` (optional, string): New notes
- `status` (optional, string): Task status ("pending", "notstarted", "finished", "completed")

### `delete_task`
Delete a task permanently.

**Parameters:**
- `task_id` (required, string): The ID of the task

## Architecture

- **DTO Layer** (`src/dto.rs`): Data transfer objects for JSON serialization
- **Executor** (`src/executor.rs`): Shell execution wrapper that calls `ms-todo-app` CLI
- **Tools** (`src/tools.rs`): MCP tool definitions and handlers
- **Main** (`src/main.rs`): MCP server initialization and stdio transport

## License

MIT
