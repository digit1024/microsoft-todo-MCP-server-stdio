use rmcp::{
    ServerHandler,
    handler::server::{
        router::tool::ToolRouter,
        wrapper::{Json, Parameters},
    },
    model::{Implementation, ServerCapabilities, ServerInfo},
    schemars, tool, tool_handler, tool_router,
};
use crate::executor::TodoExecutor;
use crate::dto::{ListOutput, TaskOutput, TaskDetailOutput};

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ListListsRequest {
    #[schemars(description = "Include virtual lists (Today, Overdue, Completed)")]
    pub include_virtual: Option<bool>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ListTasksRequest {
    #[schemars(description = "The ID of the list to query tasks from")]
    pub list_id: String,
    
    #[schemars(description = "Filter tasks by substring in title")]
    pub filter: Option<String>,
    
    #[schemars(description = "Show only tasks due or reminded today")]
    pub today: Option<bool>,
    
    #[schemars(description = "Include completed tasks")]
    pub include_finished: Option<bool>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct GetTaskRequest {
    #[schemars(description = "The ID of the task to retrieve")]
    pub task_id: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct CreateTaskRequest {
    #[schemars(description = "The ID of the list where the task should be created")]
    pub list_id: String,
    
    #[schemars(description = "Task title")]
    pub title: String,
    
    #[schemars(description = "Due date in YYYY-MM-DD format (e.g., 2025-12-31)")]
    pub due_date: Option<String>,
    
    #[schemars(description = "Reminder date and time in YYYY-MM-DDTHH:MM:SSZ format (e.g., 2025-12-31T09:00:00Z)")]
    pub reminder: Option<String>,
    
    #[schemars(description = "Task notes/description")]
    pub note: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct UpdateTaskRequest {
    #[schemars(description = "The ID of the task to update")]
    pub task_id: String,
    
    #[schemars(description = "New title")]
    pub title: Option<String>,
    
    #[schemars(description = "New due date in YYYY-MM-DD format")]
    pub due_date: Option<String>,
    
    #[schemars(description = "New reminder in YYYY-MM-DDTHH:MM:SSZ format")]
    pub reminder: Option<String>,
    
    #[schemars(description = "New notes")]
    pub note: Option<String>,
    
    #[schemars(description = "Task status: 'pending'/'notstarted' or 'finished'/'completed'")]
    pub status: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct DeleteTaskRequest {
    #[schemars(description = "The ID of the task to delete")]
    pub task_id: String,
}

// Response types for proper outputSchema generation
#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ListListsResponse {
    pub lists: Vec<ListOutput>,
}

#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
pub struct ListTasksResponse {
    pub tasks: Vec<TaskOutput>,
}

#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
pub struct CreateTaskResponse {
    pub task_id: String,
    pub message: String,
}

#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
pub struct UpdateTaskResponse {
    pub message: String,
}

#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
pub struct DeleteTaskResponse {
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct TodoService {
    executor: TodoExecutor,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl TodoService {
    pub fn new() -> Self {
        Self {
            executor: TodoExecutor::new(),
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "List all Microsoft Todo lists. Optionally include virtual lists like 'My Day' and 'Planned'.")]
    fn list_lists(
        &self,
        Parameters(ListListsRequest { include_virtual }): Parameters<ListListsRequest>,
    ) -> Result<Json<ListListsResponse>, String> {
        let include_virtual = include_virtual.unwrap_or(false);
        match self.executor.list_lists(include_virtual) {
            Ok(lists) => Ok(Json(ListListsResponse { lists })),
            Err(e) => Err(e.to_string()),
        }
    }

    #[tool(description = "List tasks in a specific list. Supports filtering by text, today's date, and completion status.")]
    fn list_tasks(
        &self,
        Parameters(ListTasksRequest {
            list_id,
            filter,
            today,
            include_finished,
        }): Parameters<ListTasksRequest>,
    ) -> Result<Json<ListTasksResponse>, String> {
        match self.executor.list_tasks(
            &list_id,
            filter.as_deref(),
            today.unwrap_or(false),
            include_finished.unwrap_or(false),
        ) {
            Ok(tasks) => Ok(Json(ListTasksResponse { tasks })),
            Err(e) => Err(e.to_string()),
        }
    }

    #[tool(description = "Get detailed information about a specific task by ID.")]
    fn get_task(
        &self,
        Parameters(GetTaskRequest { task_id }): Parameters<GetTaskRequest>,
    ) -> Result<Json<TaskDetailOutput>, String> {
        match self.executor.get_task(&task_id) {
            Ok(task) => Ok(Json(task)),
            Err(e) => Err(e.to_string()),
        }
    }

    #[tool(description = "Create a new task in a list. Supports optional due date, reminder, and notes.")]
    fn create_task(
        &self,
        Parameters(CreateTaskRequest {
            list_id,
            title,
            due_date,
            reminder,
            note,
        }): Parameters<CreateTaskRequest>,
    ) -> Result<Json<CreateTaskResponse>, String> {
        match self.executor.create_task(
            &list_id,
            &title,
            due_date.as_deref(),
            reminder.as_deref(),
            note.as_deref(),
        ) {
            Ok(task_id) => Ok(Json(CreateTaskResponse {
                task_id,
                message: "Task created successfully".to_string(),
            })),
            Err(e) => Err(e.to_string()),
        }
    }

    #[tool(description = "Update an existing task. Only specified fields will be updated.")]
    fn update_task(
        &self,
        Parameters(UpdateTaskRequest {
            task_id,
            title,
            due_date,
            reminder,
            note,
            status,
        }): Parameters<UpdateTaskRequest>,
    ) -> Result<Json<UpdateTaskResponse>, String> {
        match self.executor.update_task(
            &task_id,
            title.as_deref(),
            due_date.as_deref(),
            reminder.as_deref(),
            note.as_deref(),
            status.as_deref(),
        ) {
            Ok(_) => Ok(Json(UpdateTaskResponse {
                message: "Task updated successfully".to_string(),
            })),
            Err(e) => Err(e.to_string()),
        }
    }

    #[tool(description = "Delete a task permanently. This action cannot be undone.")]
    fn delete_task(
        &self,
        Parameters(DeleteTaskRequest { task_id }): Parameters<DeleteTaskRequest>,
    ) -> Result<Json<DeleteTaskResponse>, String> {
        match self.executor.delete_task(&task_id) {
            Ok(_) => Ok(Json(DeleteTaskResponse {
                message: "Task deleted successfully".to_string(),
            })),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[tool_handler]
impl ServerHandler for TodoService {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            server_info: Implementation::from_build_env(),
            instructions: Some("Microsoft Todo MCP Server - Manage your Microsoft Todo tasks via MCP protocol".into()),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_lists_request_deserialization() {
        let json = r#"{"include_virtual": true}"#;
        let req: ListListsRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.include_virtual, Some(true));
    }

    #[test]
    fn test_list_tasks_request_deserialization() {
        let json = r#"{"list_id": "list-1", "filter": "test", "today": false, "include_finished": true}"#;
        let req: ListTasksRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.list_id, "list-1");
        assert_eq!(req.filter, Some("test".to_string()));
        assert_eq!(req.today, Some(false));
        assert_eq!(req.include_finished, Some(true));
    }

    #[test]
    fn test_create_task_request_deserialization() {
        let json = r#"{"list_id": "list-1", "title": "New Task", "due_date": "2025-12-31", "reminder": "2025-12-31T09:00:00Z", "note": "Test note"}"#;
        let req: CreateTaskRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.list_id, "list-1");
        assert_eq!(req.title, "New Task");
        assert_eq!(req.due_date, Some("2025-12-31".to_string()));
        assert_eq!(req.reminder, Some("2025-12-31T09:00:00Z".to_string()));
        assert_eq!(req.note, Some("Test note".to_string()));
    }

    #[test]
    fn test_update_task_request_deserialization() {
        let json = r#"{"task_id": "task-1", "title": "Updated Title", "status": "completed"}"#;
        let req: UpdateTaskRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.task_id, "task-1");
        assert_eq!(req.title, Some("Updated Title".to_string()));
        assert_eq!(req.status, Some("completed".to_string()));
    }

    #[test]
    fn test_delete_task_request_deserialization() {
        let json = r#"{"task_id": "task-1"}"#;
        let req: DeleteTaskRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.task_id, "task-1");
    }

    #[test]
    fn test_todo_service_creation() {
        let service = TodoService::new();
        let info = service.get_info();
        assert!(info.instructions.is_some());
        assert!(info.instructions.unwrap().contains("Microsoft Todo"));
    }
}
