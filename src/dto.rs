use serde::{Deserialize, Serialize};
use rmcp::schemars;

#[derive(Serialize, Deserialize, Debug, Clone, schemars::JsonSchema)]
pub struct ListOutput {
    pub id: String,
    pub name: String,
    pub task_count: u32,
    pub is_virtual: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, schemars::JsonSchema)]
pub struct TaskOutput {
    pub id: String,
    pub title: String,
    pub status: String,
    pub due_date: Option<String>,
    pub reminder_date: Option<String>,
    pub notes: String,
    pub tags: Vec<String>,
    pub list_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, schemars::JsonSchema)]
pub struct TaskDetailOutput {
    pub id: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub due_date: Option<String>,
    pub reminder_date: Option<String>,
    pub completion_date: Option<String>,
    pub notes: String,
    pub tags: Vec<String>,
    pub list_id: Option<String>,
    pub created_date: String,
    pub modified_date: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SuccessResponse<T> {
    pub success: bool,
    #[serde(flatten)]
    pub data: T,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SuccessMessageResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ErrorResponse {
    pub success: bool,
    pub error: ErrorDetail,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ErrorDetail {
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_output_serialization() {
        let list = ListOutput {
            id: "list-123".to_string(),
            name: "Test List".to_string(),
            task_count: 5,
            is_virtual: false,
        };

        let json = serde_json::to_string(&list).unwrap();
        let deserialized: ListOutput = serde_json::from_str(&json).unwrap();
        
        assert_eq!(list.id, deserialized.id);
        assert_eq!(list.name, deserialized.name);
        assert_eq!(list.task_count, deserialized.task_count);
        assert_eq!(list.is_virtual, deserialized.is_virtual);
    }

    #[test]
    fn test_task_output_serialization() {
        let task = TaskOutput {
            id: "task-456".to_string(),
            title: "Test Task".to_string(),
            status: "NotStarted".to_string(),
            due_date: Some("2025-12-31".to_string()),
            reminder_date: Some("2025-12-31T09:00:00Z".to_string()),
            notes: "Test notes".to_string(),
            tags: vec!["tag1".to_string(), "tag2".to_string()],
            list_id: Some("list-123".to_string()),
        };

        let json = serde_json::to_string(&task).unwrap();
        let deserialized: TaskOutput = serde_json::from_str(&json).unwrap();
        
        assert_eq!(task.id, deserialized.id);
        assert_eq!(task.title, deserialized.title);
        assert_eq!(task.status, deserialized.status);
        assert_eq!(task.due_date, deserialized.due_date);
        assert_eq!(task.reminder_date, deserialized.reminder_date);
        assert_eq!(task.notes, deserialized.notes);
        assert_eq!(task.tags, deserialized.tags);
        assert_eq!(task.list_id, deserialized.list_id);
    }

    #[test]
    fn test_task_detail_output_serialization() {
        let task = TaskDetailOutput {
            id: "task-789".to_string(),
            title: "Detailed Task".to_string(),
            status: "Completed".to_string(),
            priority: "High".to_string(),
            due_date: Some("2025-12-31".to_string()),
            reminder_date: None,
            completion_date: Some("2025-12-30".to_string()),
            notes: "Detailed notes".to_string(),
            tags: vec![],
            list_id: Some("list-123".to_string()),
            created_date: "2025-01-01 10:00:00".to_string(),
            modified_date: "2025-12-30 15:30:00".to_string(),
        };

        let json = serde_json::to_string(&task).unwrap();
        let deserialized: TaskDetailOutput = serde_json::from_str(&json).unwrap();
        
        assert_eq!(task.id, deserialized.id);
        assert_eq!(task.title, deserialized.title);
        assert_eq!(task.status, deserialized.status);
        assert_eq!(task.priority, deserialized.priority);
        assert_eq!(task.completion_date, deserialized.completion_date);
    }

    #[test]
    fn test_error_response_parsing() {
        let error_json = r#"{"success": false, "error": {"message": "Task not found"}}"#;
        let error: ErrorResponse = serde_json::from_str(error_json).unwrap();
        
        assert!(!error.success);
        assert_eq!(error.error.message, "Task not found");
    }

    #[test]
    fn test_success_message_response_parsing() {
        let success_json = r#"{"success": true, "message": "Task created with ID: task-123"}"#;
        let response: SuccessMessageResponse = serde_json::from_str(success_json).unwrap();
        
        assert!(response.success);
        assert_eq!(response.message, "Task created with ID: task-123");
    }
}
