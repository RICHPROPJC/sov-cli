//! Common helper functions for integration tests
//!
//! This module provides utilities for running sov-cli commands,
//! capturing output, and parsing JSON responses.

use serde_json::Value;
use std::process::{Command, Stdio};

/// Result type for CLI command execution
#[derive(Debug)]
pub struct CliResult {
    #[allow(dead_code)]
    pub success: bool,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub data: Option<Value>,
    #[allow(dead_code)]
    pub error: Option<String>,
}

/// Run a sov-cli command with the given arguments
///
/// # Arguments
/// * `args` - Command line arguments to pass to sov-cli
///
/// # Returns
/// `CliResult` containing parsed JSON response and execution details
///
/// # Example
/// ```ignore
/// let result = run_sov_cli(&["search", "rust", "--depth", "shallow"]);
/// assert!(result.success);
/// ```
pub fn run_sov_cli(args: &[&str]) -> CliResult {
    let output = Command::new("cargo")
        .args(["run", "--"])
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("Failed to execute sov-cli");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let exit_code = output.status.code().unwrap_or(-1);

    // Parse JSON output
    let (success, data, error) = parse_cli_output(&stdout);

    CliResult {
        success,
        exit_code,
        stdout,
        stderr,
        data,
        error,
    }
}

/// Run a sov-cli command with a timeout (in seconds)
///
/// # Arguments
/// * `args` - Command line arguments
/// * `timeout_secs` - Maximum time to wait for command completion
///
/// # Returns
/// `CliResult` or error if timeout occurs
#[allow(dead_code)]
pub fn run_sov_cli_with_timeout(args: &[&str], timeout_secs: u64) -> Result<CliResult, String> {
    use std::time::Instant;

    let start = Instant::now();

    // For simplicity, we just run the command normally
    // In a real implementation, you'd use a proper timeout mechanism
    let result = run_sov_cli(args);

    let elapsed = start.elapsed().as_secs();
    if elapsed > timeout_secs {
        Err(format!(
            "Command exceeded timeout of {} seconds",
            timeout_secs
        ))
    } else {
        Ok(result)
    }
}

/// Parse JSON output from sov-cli
///
/// # Arguments
/// * `output` - Raw stdout string from CLI
///
/// # Returns
/// Tuple of (success: bool, data: Option<Value>, error: Option<String>)
pub fn parse_cli_output(output: &str) -> (bool, Option<Value>, Option<String>) {
    // Skip any non-JSON lines (e.g., cargo build output)
    let json_str = output
        .lines()
        .find(|line| line.trim_start().starts_with('{'))
        .unwrap_or("");

    if json_str.is_empty() {
        return (false, None, Some("No JSON output found".to_string()));
    }

    match serde_json::from_str::<Value>(json_str) {
        Ok(parsed) => {
            let success = parsed
                .get("success")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let data = parsed.get("data").cloned();
            let error = parsed
                .get("error")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            (success, data, error)
        }
        Err(e) => (false, None, Some(format!("Failed to parse JSON: {}", e))),
    }
}

/// Assert that a CLI result was successful
///
/// # Panics
/// If the result indicates failure
#[allow(dead_code)]
pub fn assert_success(result: &CliResult) -> &CliResult {
    if !result.success {
        panic!(
            "Command failed unexpectedly\nstdout: {}\nstderr: {}\nerror: {:?}",
            result.stdout, result.stderr, result.error
        );
    }
    result
}

/// Assert that a CLI result failed with an error
///
/// # Panics
/// If the result indicates success
#[allow(dead_code)]
pub fn assert_error(result: &CliResult) -> &CliResult {
    if result.success {
        panic!(
            "Command succeeded but was expected to fail\nstdout: {}\ndata: {:?}",
            result.stdout, result.data
        );
    }
    result
}

/// Extract a field from JSON data
///
/// # Arguments
/// * `data` - Optional JSON value
/// * `key` - Key to extract
///
/// # Returns
/// The value if present, None otherwise
pub fn extract_field(data: &Option<Value>, key: &str) -> Option<Value> {
    data.as_ref()?.get(key).cloned()
}

/// Extract a string field from JSON data
///
/// # Arguments
/// * `data` - Optional JSON value
/// * `key` - Key to extract
///
/// # Returns
/// The string value if present, None otherwise
pub fn extract_str(data: &Option<Value>, key: &str) -> Option<String> {
    extract_field(data, key)?.as_str().map(|s| s.to_string())
}

/// Check if a result contains a specific field with a specific value
///
/// # Arguments
/// * `result` - CLI result to check
/// * `field_path` - Dot-separated path to the field (e.g., "status", "results.0.url")
/// * `expected` - Expected value
///
/// # Returns
/// true if the field exists and matches the expected value
pub fn has_field_value(result: &CliResult, field_path: &str, expected: &str) -> bool {
    let data = match &result.data {
        Some(d) => d,
        None => return false,
    };

    let parts: Vec<&str> = field_path.split('.').collect();
    let mut current = data;

    for part in parts {
        if let Ok(idx) = part.parse::<usize>() {
            // Array index
            current = match current.as_array() {
                Some(arr) if idx < arr.len() => &arr[idx],
                _ => return false,
            };
        } else {
            // Object key
            current = match current.get(part) {
                Some(v) => v,
                None => return false,
            };
        }
    }

    current.as_str().map(|s| s == expected).unwrap_or(false)
}

/// Wait for a condition to be true, with timeout
///
/// # Arguments
/// * `condition` - Function that returns true when condition is met
/// * `timeout_secs` - Maximum time to wait
/// * `interval_ms` - Check interval in milliseconds
///
/// # Returns
/// true if condition was met, false if timeout occurred
#[allow(dead_code)]
pub fn wait_for_condition<F>(mut condition: F, timeout_secs: u64, interval_ms: u64) -> bool
where
    F: FnMut() -> bool,
{
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let timeout = Duration::from_secs(timeout_secs);
    let interval = Duration::from_millis(interval_ms);

    while start.elapsed() < timeout {
        if condition() {
            return true;
        }
        std::thread::sleep(interval);
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cli_output_success() {
        let json = r#"{"success": true, "data": {"status": "ok"}}"#;
        let (success, data, error) = parse_cli_output(json);
        assert!(success);
        assert!(data.is_some());
        assert!(error.is_none());
    }

    #[test]
    fn test_parse_cli_output_error() {
        let json = r#"{"success": false, "error": "something went wrong"}"#;
        let (success, data, error) = parse_cli_output(json);
        assert!(!success);
        assert!(data.is_none());
        assert_eq!(error, Some("something went wrong".to_string()));
    }

    #[test]
    fn test_extract_str() {
        let data = Some(serde_json::json!({"key": "value"}));
        assert_eq!(extract_str(&data, "key"), Some("value".to_string()));
        assert_eq!(extract_str(&data, "missing"), None);
    }

    #[test]
    fn test_has_field_value() {
        let result = CliResult {
            success: true,
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            data: Some(
                serde_json::json!({"status": "ok", "items": [{"url": "http://example.com"}]}),
            ),
            error: None,
        };
        assert!(has_field_value(&result, "status", "ok"));
        assert!(has_field_value(
            &result,
            "items.0.url",
            "http://example.com"
        ));
        assert!(!has_field_value(&result, "status", "not-ok"));
    }
}
