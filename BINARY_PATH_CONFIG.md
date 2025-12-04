# Binary Path Configuration

## Configuration Required

The path to the `ms-todo-app` executable **must** be configured via the `MS_TODO_BINARY` environment variable.

**No hardcoded paths are used** - the server requires explicit configuration.

## Setting the Environment Variable

### For Current Session

```bash
export MS_TODO_BINARY=/path/to/ms-todo-app
```

### Permanent Configuration

Add to your shell profile:

**For zsh (default on Pop OS):**
```bash
echo 'export MS_TODO_BINARY=/path/to/ms-todo-app' >> ~/.zshrc
source ~/.zshrc
```

**For bash:**
```bash
echo 'export MS_TODO_BINARY=/path/to/ms-todo-app' >> ~/.bashrc
source ~/.bashrc
```

### Example

```bash
export MS_TODO_BINARY=/home/digit1024/proj/msToDO/target/release/ms-todo-app
```

## Error Messages

If `MS_TODO_BINARY` is not set, you'll see:
```
MS_TODO_BINARY environment variable is not set.
Please set it to the path of the ms-todo-app binary.
Example: export MS_TODO_BINARY=/path/to/ms-todo-app
```

If the path doesn't exist:
```
ms-todo-app binary not found at path specified in MS_TODO_BINARY: /path/to/ms-todo-app
Please ensure the path is correct and the binary exists.
```

## MCP Client Configuration

Some MCP clients support environment variable configuration in their config:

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

## Integration Tests

Integration tests use the same `MS_TODO_BINARY` environment variable, or you can use `MS_TODO_TEST_BINARY` for a test-specific path:

```bash
export MS_TODO_BINARY=/path/to/ms-todo-app
cargo test --test integration_tests -- --ignored
```

## Summary

| Configuration | Type | Required |
|---------------|------|----------|
| `MS_TODO_BINARY` | Environment Variable | **Yes** |
| `MS_TODO_TEST_BINARY` | Environment Variable (tests only) | Optional |

**The server will not start without `MS_TODO_BINARY` being set.**
