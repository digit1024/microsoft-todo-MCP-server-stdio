# JSON Parsing Error Tests

This document describes the comprehensive test suite for JSON parsing error handling.

## Overview

Added **21 new tests** specifically targeting JSON parsing errors and edge cases, bringing the total test count from 21 to **42 tests** (all passing ✅).

## Test Categories

### 1. Malformed JSON Tests

Tests for invalid or incomplete JSON syntax:

- **`test_parse_list_output_malformed_json`**: Incomplete JSON (missing closing braces)
- **`test_parse_list_output_invalid_json_syntax`**: Invalid JSON syntax (unquoted keys)
- **`test_parse_task_output_malformed_json`**: Incomplete task JSON
- **`test_parse_task_detail_output_malformed_json`**: Incomplete task detail JSON
- **`test_parse_create_task_output_malformed_json`**: Incomplete create response JSON
- **`test_parse_task_output_partial_json_object`**: Missing closing brace

**Expected Behavior**: All should return errors with messages containing "Failed to parse JSON"

### 2. Missing Fields Tests

Tests for JSON with missing required fields:

- **`test_parse_list_output_missing_required_fields`**: Missing `task_count` and `is_virtual`
- **`test_parse_task_output_missing_fields`**: Missing required task fields
- **`test_parse_task_detail_output_missing_fields`**: Missing required detail fields

**Expected Behavior**: Should return errors with messages containing "Failed to parse [type] data" or "missing field"

### 3. Edge Case Tests

Tests for unusual but valid scenarios:

- **`test_parse_list_output_empty_string`**: Empty input
- **`test_parse_list_output_whitespace_only`**: Only whitespace
- **`test_parse_list_output_multiple_empty_lines`**: Multiple empty lines
- **`test_parse_list_output_no_success_field`**: Missing `success` field
- **`test_parse_list_output_null_data`**: Null data field
- **`test_parse_list_output_very_long_line`**: Very long JSON (10,000+ chars)
- **`test_parse_task_output_with_null_optional_fields`**: Null optional fields (should work)

**Expected Behavior**: 
- Empty/whitespace: Should return empty results
- No success field: Should skip (empty results)
- Null data: Should error
- Very long: Should work if valid JSON
- Null optionals: Should work (null is valid for Option types)

### 4. Error Response Tests

Tests for error handling in responses:

- **`test_parse_list_output_error_without_message`**: Error object without message field
- **`test_parse_create_task_output_no_message`**: Success but no message field

**Expected Behavior**: Should handle gracefully with appropriate error messages

### 5. Mixed Content Tests

Tests for mixed valid/invalid content:

- **`test_parse_list_output_multiple_mixed_valid_invalid`**: Valid JSON followed by invalid JSON

**Expected Behavior**: Should fail on first invalid line with appropriate error

### 6. Unicode and Special Characters

Tests for internationalization:

- **`test_parse_list_output_unicode_and_special_chars`**: Unicode emojis and special characters

**Expected Behavior**: Should parse correctly (JSON supports Unicode)

### 7. Type Mismatch Tests

Tests for wrong data types:

- **`test_parse_list_output_wrong_data_type`**: String field with number value

**Expected Behavior**: May succeed if serde can convert, or fail gracefully

## Test Results

```
✅ 42 tests passing
❌ 0 tests failing
⚠️  5 integration tests ignored (optional)
```

## Running JSON Parsing Tests

### Run all executor tests (includes JSON parsing tests):
```bash
cargo test executor::tests
```

### Run specific JSON parsing test:
```bash
cargo test test_parse_list_output_malformed_json
```

### Run all tests with verbose output:
```bash
cargo test -- --nocapture
```

## Error Message Patterns

The tests verify that error messages follow these patterns:

1. **Malformed JSON**: `"Failed to parse JSON: <line content>"`
2. **Missing fields**: `"Failed to parse [type] data"` or `"missing field [field_name]"`
3. **EOF errors**: Contains `"EOF"` or `"Failed to parse JSON"`
4. **Unknown errors**: `"Unknown error"` when error object has no message

## Coverage

The JSON parsing tests cover:

- ✅ Invalid JSON syntax
- ✅ Incomplete JSON (EOF errors)
- ✅ Missing required fields
- ✅ Type mismatches
- ✅ Null values
- ✅ Empty/whitespace input
- ✅ Unicode and special characters
- ✅ Very long JSON strings
- ✅ Mixed valid/invalid content
- ✅ Error responses without messages
- ✅ Missing optional fields

## Key Improvements

1. **Comprehensive Error Handling**: All JSON parsing paths now have test coverage
2. **Edge Case Coverage**: Tests handle unusual but possible scenarios
3. **Clear Error Messages**: Tests verify error messages are informative
4. **No Panics**: All error cases return `Result` types, never panic

## Example Test Output

```rust
test executor::tests::test_parse_list_output_malformed_json ... ok
test executor::tests::test_parse_list_output_missing_required_fields ... ok
test executor::tests::test_parse_task_output_malformed_json ... ok
```

All tests verify that:
1. Errors are returned (not panics)
2. Error messages are descriptive
3. Valid JSON still parses correctly
4. Edge cases are handled gracefully
