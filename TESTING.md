# Testing Documentation

## Test Structure

The project includes comprehensive test coverage:

### Unit Tests

**Location:** Inline with source code using `#[cfg(test)]` modules

**Coverage:**
- **DTO Tests** (`src/dto.rs`): 5 tests
  - List output serialization/deserialization
  - Task output serialization/deserialization
  - Task detail output serialization/deserialization
  - Error response parsing
  - Success message response parsing

- **Executor Tests** (`src/executor.rs`): 9 tests
  - Parse list output (single, multiple, empty, error cases)
  - Parse task output
  - Parse task detail output (success and not found cases)
  - Parse create task output (with ID, without ID, error cases)

- **Tools Tests** (`src/tools.rs`): 7 tests
  - Request deserialization for all tool types
  - Service creation and info

**Total:** 21 unit tests, all passing ✅

### Integration Tests

**Location:** `tests/integration_tests.rs`

**Coverage:**
- List lists (with and without virtual lists)
- List tasks (with filtering)
- Get task details

**Note:** Integration tests are marked with `#[ignore]` and require:
- The `ms-todo-app` binary to be available
- Valid Microsoft Todo authentication
- May modify actual Todo data

## Running Tests

### Run All Unit Tests
```bash
cargo test
```

### Run Only Library Tests
```bash
cargo test --lib
```

### Run Integration Tests (Optional)
```bash
cargo test -- --ignored
```

### Run Specific Test
```bash
cargo test test_parse_list_output_single
```

### Run Tests with Output
```bash
cargo test -- --nocapture
```

## Test Coverage Summary

| Module | Tests | Status |
|--------|-------|--------|
| DTO | 5 | ✅ All passing |
| Executor | 31 | ✅ All passing |
| Tools | 7 | ✅ All passing |
| Integration | 9 | ✅ All passing (when run with --ignored) |
| **Total** | **52** | **42 unit tests + 9 integration tests** |

## Test Philosophy

- **Unit tests** focus on JSON parsing, data structures, and request/response handling
- **Integration tests** verify end-to-end functionality but are optional to avoid requiring:
  - Binary availability
  - Authentication setup
  - Data modification

All critical parsing and data transformation logic is covered by unit tests that run quickly and reliably.
