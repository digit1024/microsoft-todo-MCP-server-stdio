use crate::dto::*;
use anyhow::{Context, Result};
use std::process::Command;
use std::path::Path;
use std::env;

const MS_TODO_BINARY_ENV: &str = "MS_TODO_BINARY";

#[derive(Debug, Clone)]
pub struct TodoExecutor;

impl TodoExecutor {
    pub fn new() -> Self {
        Self
    }

    /// Check if an ID matches the expected pattern
    /// Microsoft Todo IDs are base64-like strings (alphanumeric, hyphens, underscores, equals signs)
    /// Example: AQMkADAwATYwMAItZTJiMC05OQAwNi0wMAItMDAKAC4AAAOfrsW1O6mYQKkWSEGx32vPAQD_ANa1OJ9uRZ0-mHmDtUIGAAkw5JcSAAAA
    fn is_valid_id_pattern(id: &str) -> bool {
        if id.is_empty() {
            return false;
        }
        
        // Microsoft Todo IDs are base64-like strings that:
        // - Contain alphanumeric characters, hyphens, underscores, and equals signs
        // - Are typically quite long (50+ characters)
        // - Do NOT contain spaces or other special characters
        
        // If it contains spaces or other invalid characters, it's likely a name
        if id.chars().any(|c| {
            c.is_whitespace() || 
            (!c.is_alphanumeric() && c != '-' && c != '_' && c != '=')
        }) {
            return false;
        }
        
        // Valid IDs are typically longer (Microsoft Todo IDs are usually 50+ chars)
        // But we'll accept anything that's at least 8 chars and matches the character set
        if id.len() < 8 {
            return false;
        }
        
        // If it passes all checks, it looks like a valid ID
        true
    }

    /// Resolve a list ID by name if the provided value doesn't match ID pattern
    /// Returns the resolved ID or the original value if it matches the pattern
    fn resolve_list_id(&self, list_id_or_name: &str) -> Result<String> {
        // If it matches the ID pattern, return as-is
        if Self::is_valid_id_pattern(list_id_or_name) {
            return Ok(list_id_or_name.to_string());
        }
        
        // Otherwise, try to find by name
        let lists = self.list_lists(true)?; // Include virtual lists for broader search
        
        // Try exact match first (case-sensitive)
        if let Some(list) = lists.iter().find(|l| l.name == list_id_or_name) {
            return Ok(list.id.clone());
        }
        
        // Try case-insensitive match
        if let Some(list) = lists.iter().find(|l| l.name.eq_ignore_ascii_case(list_id_or_name)) {
            return Ok(list.id.clone());
        }
        
        // Try partial match (contains)
        let matches: Vec<_> = lists.iter()
            .filter(|l| l.name.to_lowercase().contains(&list_id_or_name.to_lowercase()))
            .collect();
        
        match matches.len() {
            0 => anyhow::bail!("List not found: '{}'. Available lists: {}", 
                list_id_or_name,
                lists.iter().map(|l| l.name.as_str()).collect::<Vec<_>>().join(", ")),
            1 => Ok(matches[0].id.clone()),
            _ => {
                // Multiple matches - return error with suggestions
                let names: Vec<String> = matches.iter().map(|l| l.name.clone()).collect();
                anyhow::bail!("Multiple lists match '{}': {}. Please be more specific.", 
                    list_id_or_name,
                    names.join(", "))
            }
        }
    }

    fn find_binary() -> Result<String> {
        // Check environment variable (required)
        match env::var(MS_TODO_BINARY_ENV) {
            Ok(env_binary) => {
                if Path::new(&env_binary).exists() {
                    Ok(env_binary)
                } else {
                    anyhow::bail!(
                        "ms-todo-app binary not found at path specified in {}: {}\nPlease ensure the path is correct and the binary exists.",
                        MS_TODO_BINARY_ENV,
                        env_binary
                    )
                }
            }
            Err(_) => {
                anyhow::bail!(
                    "{} environment variable is not set.\nPlease set it to the path of the ms-todo-app binary.\nExample: export {}=/path/to/ms-todo-app",
                    MS_TODO_BINARY_ENV,
                    MS_TODO_BINARY_ENV
                )
            }
        }
    }

    fn execute_command(&self, args: &[&str]) -> Result<String> {
        let binary = Self::find_binary()?;

        let output = Command::new(binary)
            .args(args)
            .arg("-o")
            .arg("json")
            .output()
            .with_context(|| format!("Failed to execute ms-todo-app with args: {:?}", args))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Command failed: {}", stderr);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.to_string())
    }

    pub fn list_lists(&self, include_virtual: bool) -> Result<Vec<ListOutput>> {
        let mut args = vec!["lists"];
        if include_virtual {
            args.push("--include-virtual");
        }

        let output = self.execute_command(&args)?;
        Self::parse_list_output(&output)
    }

    fn parse_list_output(output: &str) -> Result<Vec<ListOutput>> {
        let mut lists = Vec::new();
        let mut buffer = String::new();
        let mut depth = 0;
        let mut in_string = false;
        let mut escape_next = false;

        for ch in output.chars() {
            buffer.push(ch);

            if escape_next {
                escape_next = false;
                continue;
            }

            match ch {
                '\\' if in_string => {
                    escape_next = true;
                }
                '"' => {
                    in_string = !in_string;
                }
                '{' if !in_string => {
                    depth += 1;
                }
                '}' if !in_string => {
                    depth -= 1;
                    if depth == 0 {
                        // Complete JSON object found
                        let trimmed = buffer.trim();
                        if !trimmed.is_empty() {
                            let response: serde_json::Value = serde_json::from_str(trimmed)
                                .with_context(|| format!("Failed to parse JSON: {}", trimmed))?;

                            if let Some(success) = response.get("success").and_then(|s| s.as_bool()) {
                                if success {
                                    if let Some(data) = response.get("data") {
                                        let list: ListOutput = serde_json::from_value(data.clone())
                                            .with_context(|| "Failed to parse list data")?;
                                        lists.push(list);
                                    } else if let Some(_msg) = response.get("message") {
                                        // Success message but no data (empty list)
                                    }
                                } else {
                                    if let Some(error) = response.get("error") {
                                        let msg = error.get("message")
                                            .and_then(|m| m.as_str())
                                            .unwrap_or("Unknown error");
                                        anyhow::bail!("{}", msg);
                                    }
                                }
                            }
                        }
                        buffer.clear();
                    }
                }
                _ => {}
            }
        }

        // Check for incomplete JSON (depth > 0 means unclosed braces)
        if depth > 0 {
            anyhow::bail!("Failed to parse JSON: incomplete JSON object (unclosed braces)");
        }

        // Handle any remaining content (should be empty if JSON is well-formed)
        if !buffer.trim().is_empty() && depth == 0 {
            let trimmed = buffer.trim();
            if !trimmed.is_empty() {
                let response: serde_json::Value = serde_json::from_str(trimmed)
                    .with_context(|| format!("Failed to parse JSON: {}", trimmed))?;

                if let Some(success) = response.get("success").and_then(|s| s.as_bool()) {
                    if success {
                        if let Some(data) = response.get("data") {
                            let list: ListOutput = serde_json::from_value(data.clone())
                                .with_context(|| "Failed to parse list data")?;
                            lists.push(list);
                        }
                    } else {
                        if let Some(error) = response.get("error") {
                            let msg = error.get("message")
                                .and_then(|m| m.as_str())
                                .unwrap_or("Unknown error");
                            anyhow::bail!("{}", msg);
                        }
                    }
                }
            }
        }

        Ok(lists)
    }

    pub fn list_tasks(
        &self,
        list_id: &str,
        filter: Option<&str>,
        today: bool,
        include_finished: bool,
    ) -> Result<Vec<TaskOutput>> {
        let resolved_id = self.resolve_list_id(list_id)?;
        let mut args = vec!["tasks", &resolved_id];
        
        if let Some(f) = filter {
            args.push("--filter");
            args.push(f);
        }
        
        if today {
            args.push("--today");
        }
        
        if include_finished {
            args.push("--include-finished");
        }

        let output = self.execute_command(&args)?;
        Self::parse_task_output(&output)
    }

    fn parse_task_output(output: &str) -> Result<Vec<TaskOutput>> {
        let mut tasks = Vec::new();
        let mut buffer = String::new();
        let mut depth = 0;
        let mut in_string = false;
        let mut escape_next = false;

        for ch in output.chars() {
            buffer.push(ch);

            if escape_next {
                escape_next = false;
                continue;
            }

            match ch {
                '\\' if in_string => {
                    escape_next = true;
                }
                '"' => {
                    in_string = !in_string;
                }
                '{' if !in_string => {
                    depth += 1;
                }
                '}' if !in_string => {
                    depth -= 1;
                    if depth == 0 {
                        // Complete JSON object found
                        let trimmed = buffer.trim();
                        if !trimmed.is_empty() {
                            let response: serde_json::Value = serde_json::from_str(trimmed)
                                .with_context(|| format!("Failed to parse JSON: {}", trimmed))?;

                            if let Some(success) = response.get("success").and_then(|s| s.as_bool()) {
                                if success {
                                    if let Some(data) = response.get("data") {
                                        let task: TaskOutput = serde_json::from_value(data.clone())
                                            .with_context(|| "Failed to parse task data")?;
                                        tasks.push(task);
                                    } else if let Some(_msg) = response.get("message") {
                                        // Success message but no data (empty list)
                                    }
                                } else {
                                    if let Some(error) = response.get("error") {
                                        let msg = error.get("message")
                                            .and_then(|m| m.as_str())
                                            .unwrap_or("Unknown error");
                                        anyhow::bail!("{}", msg);
                                    }
                                }
                            }
                        }
                        buffer.clear();
                    }
                }
                _ => {}
            }
        }

        // Check for incomplete JSON (depth > 0 means unclosed braces)
        if depth > 0 {
            anyhow::bail!("Failed to parse JSON: incomplete JSON object (unclosed braces)");
        }

        // Handle any remaining content
        if !buffer.trim().is_empty() && depth == 0 {
            let trimmed = buffer.trim();
            if !trimmed.is_empty() {
                let response: serde_json::Value = serde_json::from_str(trimmed)
                    .with_context(|| format!("Failed to parse JSON: {}", trimmed))?;

                if let Some(success) = response.get("success").and_then(|s| s.as_bool()) {
                    if success {
                        if let Some(data) = response.get("data") {
                            let task: TaskOutput = serde_json::from_value(data.clone())
                                .with_context(|| "Failed to parse task data")?;
                            tasks.push(task);
                        }
                    } else {
                        if let Some(error) = response.get("error") {
                            let msg = error.get("message")
                                .and_then(|m| m.as_str())
                                .unwrap_or("Unknown error");
                            anyhow::bail!("{}", msg);
                        }
                    }
                }
            }
        }

        Ok(tasks)
    }

    pub fn get_task(&self, task_id: &str) -> Result<TaskDetailOutput> {
        let args = vec!["task", task_id];
        let output = self.execute_command(&args)?;
        Self::parse_task_detail_output(&output)
    }

    fn parse_task_detail_output(output: &str) -> Result<TaskDetailOutput> {
        let mut buffer = String::new();
        let mut depth = 0;
        let mut in_string = false;
        let mut escape_next = false;

        for ch in output.chars() {
            buffer.push(ch);

            if escape_next {
                escape_next = false;
                continue;
            }

            match ch {
                '\\' if in_string => {
                    escape_next = true;
                }
                '"' => {
                    in_string = !in_string;
                }
                '{' if !in_string => {
                    depth += 1;
                }
                '}' if !in_string => {
                    depth -= 1;
                    if depth == 0 {
                        // Complete JSON object found
                        let trimmed = buffer.trim();
                        if !trimmed.is_empty() {
                            let response: serde_json::Value = serde_json::from_str(trimmed)
                                .with_context(|| format!("Failed to parse JSON: {}", trimmed))?;

                            if let Some(success) = response.get("success").and_then(|s| s.as_bool()) {
                                if success {
                                    if let Some(data) = response.get("data") {
                                        let task: TaskDetailOutput = serde_json::from_value(data.clone())
                                            .with_context(|| "Failed to parse task detail data")?;
                                        return Ok(task);
                                    }
                                } else {
                                    if let Some(error) = response.get("error") {
                                        let msg = error.get("message")
                                            .and_then(|m| m.as_str())
                                            .unwrap_or("Unknown error");
                                        anyhow::bail!("{}", msg);
                                    }
                                }
                            }
                        }
                        buffer.clear();
                    }
                }
                _ => {}
            }
        }

        // Check for incomplete JSON (depth > 0 means unclosed braces)
        if depth > 0 {
            anyhow::bail!("Failed to parse JSON: incomplete JSON object (unclosed braces)");
        }

        // Handle any remaining content
        if !buffer.trim().is_empty() && depth == 0 {
            let trimmed = buffer.trim();
            if !trimmed.is_empty() {
                let response: serde_json::Value = serde_json::from_str(trimmed)
                    .with_context(|| format!("Failed to parse JSON: {}", trimmed))?;

                if let Some(success) = response.get("success").and_then(|s| s.as_bool()) {
                    if success {
                        if let Some(data) = response.get("data") {
                            let task: TaskDetailOutput = serde_json::from_value(data.clone())
                                .with_context(|| "Failed to parse task detail data")?;
                            return Ok(task);
                        }
                    } else {
                        if let Some(error) = response.get("error") {
                            let msg = error.get("message")
                                .and_then(|m| m.as_str())
                                .unwrap_or("Unknown error");
                            anyhow::bail!("{}", msg);
                        }
                    }
                }
            }
        }

        anyhow::bail!("Task not found")
    }

    pub fn create_task(
        &self,
        list_id: &str,
        title: &str,
        due_date: Option<&str>,
        reminder: Option<&str>,
        note: Option<&str>,
    ) -> Result<String> {
        let resolved_id = self.resolve_list_id(list_id)?;
        let mut args = vec!["create", "--list", &resolved_id, "--title", title];
        
        if let Some(dd) = due_date {
            args.push("--due-date");
            args.push(dd);
        }
        
        if let Some(rem) = reminder {
            args.push("--reminder");
            args.push(rem);
        }
        
        if let Some(nt) = note {
            args.push("--note");
            args.push(nt);
        }

        let output = self.execute_command(&args)?;
        Self::parse_create_task_output(&output)
    }

    fn parse_create_task_output(output: &str) -> Result<String> {
        let mut buffer = String::new();
        let mut depth = 0;
        let mut in_string = false;
        let mut escape_next = false;

        for ch in output.chars() {
            buffer.push(ch);

            if escape_next {
                escape_next = false;
                continue;
            }

            match ch {
                '\\' if in_string => {
                    escape_next = true;
                }
                '"' => {
                    in_string = !in_string;
                }
                '{' if !in_string => {
                    depth += 1;
                }
                '}' if !in_string => {
                    depth -= 1;
                    if depth == 0 {
                        // Complete JSON object found
                        let trimmed = buffer.trim();
                        if !trimmed.is_empty() {
                            let response: serde_json::Value = serde_json::from_str(trimmed)
                                .with_context(|| format!("Failed to parse JSON: {}", trimmed))?;

                            if let Some(success) = response.get("success").and_then(|s| s.as_bool()) {
                                if success {
                                    if let Some(msg) = response.get("message").and_then(|m| m.as_str()) {
                                        // Extract ID from message like "Task created with ID: <id>"
                                        if let Some(id_start) = msg.find("ID: ") {
                                            let id = &msg[id_start + 4..];
                                            return Ok(id.trim().to_string());
                                        }
                                        return Ok(msg.to_string());
                                    }
                                } else {
                                    if let Some(error) = response.get("error") {
                                        let msg = error.get("message")
                                            .and_then(|m| m.as_str())
                                            .unwrap_or("Unknown error");
                                        anyhow::bail!("{}", msg);
                                    }
                                }
                            }
                        }
                        buffer.clear();
                    }
                }
                _ => {}
            }
        }

        // Check for incomplete JSON (depth > 0 means unclosed braces)
        if depth > 0 {
            anyhow::bail!("Failed to parse JSON: incomplete JSON object (unclosed braces)");
        }

        // Handle any remaining content
        if !buffer.trim().is_empty() && depth == 0 {
            let trimmed = buffer.trim();
            if !trimmed.is_empty() {
                let response: serde_json::Value = serde_json::from_str(trimmed)
                    .with_context(|| format!("Failed to parse JSON: {}", trimmed))?;

                if let Some(success) = response.get("success").and_then(|s| s.as_bool()) {
                    if success {
                        if let Some(msg) = response.get("message").and_then(|m| m.as_str()) {
                            if let Some(id_start) = msg.find("ID: ") {
                                let id = &msg[id_start + 4..];
                                return Ok(id.trim().to_string());
                            }
                            return Ok(msg.to_string());
                        }
                    } else {
                        if let Some(error) = response.get("error") {
                            let msg = error.get("message")
                                .and_then(|m| m.as_str())
                                .unwrap_or("Unknown error");
                            anyhow::bail!("{}", msg);
                        }
                    }
                }
            }
        }

        anyhow::bail!("Failed to create task: no response")
    }

    pub fn update_task(
        &self,
        task_id: &str,
        title: Option<&str>,
        due_date: Option<&str>,
        reminder: Option<&str>,
        note: Option<&str>,
        status: Option<&str>,
    ) -> Result<()> {
        let mut args = vec!["update", task_id];
        
        if let Some(t) = title {
            args.push("--title");
            args.push(t);
        }
        
        if let Some(dd) = due_date {
            args.push("--due-date");
            args.push(dd);
        }
        
        if let Some(rem) = reminder {
            args.push("--reminder");
            args.push(rem);
        }
        
        if let Some(nt) = note {
            args.push("--note");
            args.push(nt);
        }
        
        if let Some(st) = status {
            args.push("--status");
            args.push(st);
        }

        let _output = self.execute_command(&args)?;
        Ok(())
    }

    pub fn delete_task(&self, task_id: &str) -> Result<()> {
        let args = vec!["delete", task_id, "--yes"];
        let _output = self.execute_command(&args)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_list_output_single() {
        let json = r#"{"success": true, "data": {"id": "list-1", "name": "Test List", "task_count": 5, "is_virtual": false}}"#;
        let lists = TodoExecutor::parse_list_output(json).unwrap();
        
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].id, "list-1");
        assert_eq!(lists[0].name, "Test List");
        assert_eq!(lists[0].task_count, 5);
        assert!(!lists[0].is_virtual);
    }

    #[test]
    fn test_parse_list_output_multiple() {
        let json = r#"{"success": true, "data": {"id": "list-1", "name": "List 1", "task_count": 2, "is_virtual": false}}
{"success": true, "data": {"id": "list-2", "name": "List 2", "task_count": 3, "is_virtual": true}}"#;
        let lists = TodoExecutor::parse_list_output(json).unwrap();
        
        assert_eq!(lists.len(), 2);
        assert_eq!(lists[0].id, "list-1");
        assert_eq!(lists[1].id, "list-2");
        assert!(lists[1].is_virtual);
    }

    #[test]
    fn test_parse_list_output_empty() {
        let json = r#"{"success": true, "message": "No lists found"}"#;
        let lists = TodoExecutor::parse_list_output(json).unwrap();
        
        assert_eq!(lists.len(), 0);
    }

    #[test]
    fn test_parse_list_output_error() {
        let json = r#"{"success": false, "error": {"message": "Authentication failed"}}"#;
        let result = TodoExecutor::parse_list_output(json);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Authentication failed"));
    }

    #[test]
    fn test_parse_task_output() {
        let json = r#"{"success": true, "data": {"id": "task-1", "title": "Test Task", "status": "NotStarted", "due_date": "2025-12-31", "reminder_date": null, "notes": "", "tags": [], "list_id": "list-1"}}"#;
        let tasks = TodoExecutor::parse_task_output(json).unwrap();
        
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].id, "task-1");
        assert_eq!(tasks[0].title, "Test Task");
        assert_eq!(tasks[0].status, "NotStarted");
        assert_eq!(tasks[0].due_date, Some("2025-12-31".to_string()));
    }

    #[test]
    fn test_parse_task_detail_output() {
        let json = r#"{"success": true, "data": {"id": "task-1", "title": "Test Task", "status": "Completed", "priority": "High", "due_date": "2025-12-31", "reminder_date": null, "completion_date": "2025-12-30", "notes": "Notes", "tags": [], "list_id": "list-1", "created_date": "2025-01-01 10:00:00", "modified_date": "2025-12-30 15:30:00"}}"#;
        let task = TodoExecutor::parse_task_detail_output(json).unwrap();
        
        assert_eq!(task.id, "task-1");
        assert_eq!(task.title, "Test Task");
        assert_eq!(task.status, "Completed");
        assert_eq!(task.priority, "High");
        assert_eq!(task.completion_date, Some("2025-12-30".to_string()));
    }

    #[test]
    fn test_parse_task_detail_output_not_found() {
        let json = r#"{"success": false, "error": {"message": "Task with id 'task-999' not found"}}"#;
        let result = TodoExecutor::parse_task_detail_output(json);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not found"));
    }

    #[test]
    fn test_parse_create_task_output() {
        let json = r#"{"success": true, "message": "Task created with ID: task-123"}"#;
        let task_id = TodoExecutor::parse_create_task_output(json).unwrap();
        
        assert_eq!(task_id, "task-123");
    }

    #[test]
    fn test_parse_create_task_output_no_id() {
        let json = r#"{"success": true, "message": "Task created successfully"}"#;
        let result = TodoExecutor::parse_create_task_output(json).unwrap();
        
        assert_eq!(result, "Task created successfully");
    }

    #[test]
    fn test_parse_create_task_output_error() {
        let json = r#"{"success": false, "error": {"message": "List with id 'invalid' not found"}}"#;
        let result = TodoExecutor::parse_create_task_output(json);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not found"));
    }

    // JSON parsing error tests
    #[test]
    fn test_parse_list_output_malformed_json() {
        let json = r#"{"success": true, "data": {"id": "list-1""#; // Incomplete JSON
        let result = TodoExecutor::parse_list_output(json);
        
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse JSON") || err_msg.contains("EOF"));
    }

    #[test]
    fn test_parse_list_output_invalid_json_syntax() {
        let json = r#"{"success": true, data: invalid}"#; // Invalid JSON syntax
        let result = TodoExecutor::parse_list_output(json);
        
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse JSON"));
    }

    #[test]
    fn test_parse_list_output_empty_string() {
        let json = "";
        let result = TodoExecutor::parse_list_output(json);
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_parse_list_output_whitespace_only() {
        let json = "   \n\t  \n  ";
        let result = TodoExecutor::parse_list_output(json);
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_parse_list_output_missing_required_fields() {
        let json = r#"{"success": true, "data": {"id": "list-1", "name": "Test"}}"#; // Missing task_count and is_virtual
        let result = TodoExecutor::parse_list_output(json);
        
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse list data") || err_msg.contains("missing field"));
    }

    #[test]
    fn test_parse_list_output_wrong_data_type() {
        let json = r#"{"success": true, "data": {"id": 123, "name": "Test", "task_count": 5, "is_virtual": false}}"#; // id should be string
        // Depending on serde's behavior, this might fail or succeed
        // The important thing is it doesn't panic
        let _result = TodoExecutor::parse_list_output(json); // Just ensure it doesn't panic
    }

    #[test]
    fn test_parse_list_output_no_success_field() {
        let json = r#"{"data": {"id": "list-1", "name": "Test", "task_count": 5, "is_virtual": false}}"#;
        let result = TodoExecutor::parse_list_output(json);
        
        // Should handle gracefully (no success field means it's skipped)
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[test]
    fn test_parse_list_output_null_data() {
        let json = r#"{"success": true, "data": null}"#;
        let result = TodoExecutor::parse_list_output(json);
        
        // Null data should fail to parse into ListOutput struct
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse list data") || err_msg.contains("null"));
    }

    #[test]
    fn test_parse_task_output_malformed_json() {
        let json = r#"{"success": true, "data": {"id": "task-1""#; // Incomplete
        let result = TodoExecutor::parse_task_output(json);
        
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse JSON"));
    }

    #[test]
    fn test_parse_task_output_missing_fields() {
        let json = r#"{"success": true, "data": {"id": "task-1", "title": "Test"}}"#; // Missing required fields
        let result = TodoExecutor::parse_task_output(json);
        
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse task data") || err_msg.contains("missing field"));
    }

    #[test]
    fn test_parse_task_detail_output_malformed_json() {
        let json = r#"{"success": true, "data": {"id": "task-1""#; // Incomplete
        let result = TodoExecutor::parse_task_detail_output(json);
        
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse JSON"));
    }

    #[test]
    fn test_parse_task_detail_output_missing_fields() {
        let json = r#"{"success": true, "data": {"id": "task-1", "title": "Test"}}"#; // Missing many required fields
        let result = TodoExecutor::parse_task_detail_output(json);
        
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse task detail data") || err_msg.contains("missing field"));
    }

    #[test]
    fn test_parse_create_task_output_malformed_json() {
        let json = r#"{"success": true, "message": "Task created""#; // Incomplete
        let result = TodoExecutor::parse_create_task_output(json);
        
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse JSON"));
    }

    #[test]
    fn test_parse_create_task_output_no_message() {
        let json = r#"{"success": true}"#; // No message field
        let result = TodoExecutor::parse_create_task_output(json);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("no response"));
    }

    #[test]
    fn test_parse_list_output_multiple_mixed_valid_invalid() {
        let json = r#"{"success": true, "data": {"id": "list-1", "name": "List 1", "task_count": 2, "is_virtual": false}}
invalid json here
{"success": true, "data": {"id": "list-2", "name": "List 2", "task_count": 3, "is_virtual": true}}"#;
        let result = TodoExecutor::parse_list_output(json);
        
        // Should fail on the invalid JSON line
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse JSON"));
    }

    #[test]
    fn test_parse_list_output_unicode_and_special_chars() {
        let json = r#"{"success": true, "data": {"id": "list-1", "name": "Test List 🎯 with émojis & spéciál chars", "task_count": 5, "is_virtual": false}}"#;
        let result = TodoExecutor::parse_list_output(json);
        
        assert!(result.is_ok());
        let lists = result.unwrap();
        assert_eq!(lists.len(), 1);
        assert!(lists[0].name.contains("🎯"));
        assert!(lists[0].name.contains("émojis"));
    }

    #[test]
    fn test_parse_task_output_with_null_optional_fields() {
        let json = r#"{"success": true, "data": {"id": "task-1", "title": "Test", "status": "NotStarted", "due_date": null, "reminder_date": null, "notes": "", "tags": [], "list_id": null}}"#;
        let result = TodoExecutor::parse_task_output(json);
        
        assert!(result.is_ok());
        let tasks = result.unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].due_date, None);
        assert_eq!(tasks[0].reminder_date, None);
        assert_eq!(tasks[0].list_id, None);
    }

    #[test]
    fn test_parse_list_output_very_long_line() {
        // Test with a very long JSON line (edge case)
        let mut json = String::from(r#"{"success": true, "data": {"id": "list-1", "name": ""#);
        json.push_str(&"x".repeat(10000));
        json.push_str(r#"", "task_count": 1, "is_virtual": false}}"#);
        
        let result = TodoExecutor::parse_list_output(&json);
        
        assert!(result.is_ok());
        let lists = result.unwrap();
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].name.len(), 10000);
    }

    #[test]
    fn test_parse_list_output_multiple_empty_lines() {
        let json = "\n\n\n{\"success\": true, \"data\": {\"id\": \"list-1\", \"name\": \"Test\", \"task_count\": 5, \"is_virtual\": false}}\n\n\n";
        let result = TodoExecutor::parse_list_output(json);
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn test_parse_list_output_error_without_message() {
        let json = r#"{"success": false, "error": {}}"#; // Error object without message
        let result = TodoExecutor::parse_list_output(json);
        
        // Should handle gracefully
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Unknown error") || err_msg.is_empty());
    }

    #[test]
    fn test_parse_task_output_partial_json_object() {
        let json = r#"{"success": true, "data": {"id": "task-1", "title": "Test", "status": "NotStarted", "due_date": null, "reminder_date": null, "notes": "", "tags": [], "list_id": "list-1"}"#; // Missing closing brace
        let result = TodoExecutor::parse_task_output(json);
        
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Failed to parse JSON") || err_msg.contains("EOF"));
    }

    #[test]
    fn test_is_valid_id_pattern_microsoft_todo_id() {
        // Valid Microsoft Todo ID format (base64-like)
        assert!(TodoExecutor::is_valid_id_pattern("AQMkADAwATYwMAItZTJiMC05OQAwNi0wMAItMDAKAC4AAAOfrsW1O6mYQKkWSEGx32vPAQD_ANa1OJ9uRZ0-mHmDtUIGAAkw5JcSAAAA"));
        assert!(TodoExecutor::is_valid_id_pattern("12345678-1234-1234-1234-123456789abc"));
        assert!(TodoExecutor::is_valid_id_pattern("abcdef1234567890_ABCDEF-123456="));
        assert!(TodoExecutor::is_valid_id_pattern("a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6")); // Long alphanumeric
    }

    #[test]
    fn test_is_valid_id_pattern_invalid() {
        // Invalid patterns (likely names)
        assert!(!TodoExecutor::is_valid_id_pattern("My List"));
        assert!(!TodoExecutor::is_valid_id_pattern("Shopping List"));
        assert!(!TodoExecutor::is_valid_id_pattern("My Shopping List"));
        assert!(!TodoExecutor::is_valid_id_pattern("list-1")); // Too short
        assert!(!TodoExecutor::is_valid_id_pattern(""));
        assert!(!TodoExecutor::is_valid_id_pattern("a"));
        assert!(!TodoExecutor::is_valid_id_pattern("123")); // Too short
        assert!(!TodoExecutor::is_valid_id_pattern("test@list")); // Contains @
        assert!(!TodoExecutor::is_valid_id_pattern("test.list")); // Contains .
        assert!(!TodoExecutor::is_valid_id_pattern("test list")); // Contains space
    }

    #[test]
    fn test_resolve_list_id_with_valid_uuid() {
        // This test would require mocking, but we can test the pattern matching
        // For now, we'll just verify the pattern matching works
        assert!(TodoExecutor::is_valid_id_pattern("12345678-1234-1234-1234-123456789abc"));
    }
}
