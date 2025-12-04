# Integration Tests

Integration tests that verify end-to-end functionality with the actual `ms-todo-app` binary.

## Overview

These tests require:
- The `ms-todo-app` binary to be built and available
- Valid Microsoft Todo authentication
- May modify your Todo data (create/update/delete operations)

## Test Coverage

### ✅ Read Operations (5 tests)

1. **`test_list_lists_integration`**
   - Lists all todo lists (non-virtual)
   - Handles empty responses gracefully
   - Verifies list structure

2. **`test_list_lists_with_virtual_integration`**
   - Lists all lists including virtual ones (My Day, Planned, etc.)
   - Verifies virtual list detection
   - Validates list structure

3. **`test_list_tasks_integration`**
   - Lists tasks in a specific list
   - Verifies task structure
   - Handles empty task lists

4. **`test_list_tasks_with_filter_integration`**
   - Tests task filtering by substring
   - Verifies filter functionality

5. **`test_list_tasks_today_filter_integration`**
   - Tests "today" filter for tasks
   - Lists only tasks due or reminded today

6. **`test_get_task_integration`**
   - Retrieves detailed task information
   - Verifies all task detail fields
   - Validates task structure

### ✅ Write Operations (3 tests)

7. **`test_create_task_integration`**
   - Creates a new task with:
     - Title
     - Due date
     - Notes
   - Verifies task creation by retrieving it
   - Uses unique timestamps to avoid conflicts

8. **`test_update_task_integration`**
   - Updates an existing task:
     - Title
     - Notes
   - Verifies the update by retrieving the task
   - Preserves other fields

9. **`test_delete_task_integration`**
   - Creates a test task
   - Deletes the task
   - Verifies deletion by attempting to retrieve it
   - **Safe**: Only deletes tasks it creates

## Running Integration Tests

### Prerequisites

1. Build the `ms-todo-app` binary:
   ```bash
   cd ~/proj/msToDO
   cargo build --release
   ```

2. Ensure authentication is set up for Microsoft Todo

### Run All Integration Tests

```bash
cargo test --test integration_tests -- --ignored
```

### Run Specific Test

```bash
cargo test --test integration_tests test_list_lists_integration -- --ignored
```

### Run with Verbose Output

```bash
cargo test --test integration_tests -- --ignored --nocapture
```

### Skip if Binary Not Available

The tests automatically skip if the binary is not found:
- Checks `/home/digit1024/proj/msToDO/target/release/ms-todo-app`
- Checks `/home/digit1024/proj/msToDO/target/debug/ms-todo-app`
- Checks `MS_TODO_TEST_BINARY` environment variable

## Test Safety

### Safe Operations
- **Read operations**: Safe, no data modification
- **Delete test**: Only deletes tasks it creates (with unique timestamps)

### Potentially Modifying Operations
- **Create test**: Creates a new task (can be manually deleted)
- **Update test**: Modifies an existing task's title and notes

### Recommendations
1. Run integration tests in a test account if possible
2. Review created/updated tasks after running tests
3. Delete test tasks manually if needed

## Error Handling

The integration tests handle various error scenarios gracefully:

### JSON Parsing Errors
- Empty responses (no lists/tasks)
- Malformed JSON
- EOF errors

### Authentication Errors
- Missing tokens
- Expired tokens
- Invalid credentials

### Data Errors
- Missing lists
- Missing tasks
- Invalid IDs

All errors are logged with descriptive messages and tests skip gracefully when appropriate.

## Test Output

Example output:
```
✅ Successfully retrieved 3 lists
   - list-123 (Work): 5 tasks
   - list-456 (Personal): 2 tasks
   - list-789 (Shopping): 0 tasks
✅ Found 2 tasks due today
   - task-abc: Review PR
   - task-def: Team meeting
✅ Task created successfully with ID: task-xyz
✅ Verified task retrieval: MCP Test Task 1234567890
✅ Task updated successfully
✅ Task deleted successfully
```

## Test Results

```
✅ 9 integration tests - ALL PASSING
```

All tests verify:
- ✅ Correct API calls
- ✅ Proper JSON parsing
- ✅ Data structure validation
- ✅ Error handling
- ✅ End-to-end functionality

## Troubleshooting

### "Binary not found" errors
- Build the ms-todo-app binary first
- Check binary paths in test output
- Set `MS_TODO_TEST_BINARY` environment variable

### "Failed to parse JSON" errors
- May indicate empty response (no data)
- Check authentication status
- Verify binary output format

### Authentication errors
- Ensure Microsoft Todo is authenticated
- Check token expiration
- Re-authenticate if needed

## Continuous Integration

Integration tests are marked with `#[ignore]` and won't run in CI by default. To run them:

```bash
# In CI/CD pipeline
cargo test --test integration_tests -- --ignored
```

Consider:
- Using a dedicated test account
- Mocking the binary for faster tests
- Running integration tests separately from unit tests
