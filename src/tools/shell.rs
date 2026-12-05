//! Shell command execution tool.
//!
//! This module provides safe shell command execution with timeout handling
//! and output capture for both stdout and stderr.

use anyhow::Result;
use serde_json::Value;

/// Execute a shell command with timeout and output capture.
///
/// This function runs a shell command using `sh -c` with a specified timeout.
/// It captures both stdout and stderr, and truncates output larger than 50KB.
///
/// # Arguments
///
/// * `command` - The shell command to execute
/// * `timeout_secs` - Maximum time to wait for command completion (in seconds)
///
/// # Returns
///
/// A JSON value containing:
/// - `status`: "success" if exit code is 0, "error" otherwise
/// - `host`: The hostname where the command was executed
/// - `command`: The executed command
/// - `exit_code`: The process exit code (or -1 if unavailable)
/// - `stdout`: Standard output (truncated to 50KB if larger)
/// - `stderr`: Standard error output
/// - `truncated`: Boolean indicating if stdout was truncated
/// - `error`: Error message if command failed or timed out
pub async fn run_shell_exec(command: &str, timeout_secs: u64) -> Result<Value> {
    let hostname = gethostname::gethostname().to_string_lossy().to_string();

    if command.trim().is_empty() {
        return Ok(serde_json::json!({
            "status": "error",
            "host": hostname,
            "error": "No command provided"
        }));
    }

    let result = tokio::time::timeout(
        std::time::Duration::from_secs(timeout_secs),
        tokio::process::Command::new("sh")
            .arg("-c")
            .arg(command)
            .output(),
    )
    .await;

    match result {
        Ok(Ok(output)) => {
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            let exit_code = output.status.code().unwrap_or(-1);

            let size = stdout.len();
            let truncated = size > 50_000;
            let safe_stdout = if truncated {
                stdout[..50_000].to_string()
            } else {
                stdout
            };

            Ok(serde_json::json!({
                "status": if exit_code == 0 { "success" } else { "error" },
                "host": hostname,
                "command": command,
                "exit_code": exit_code,
                "stdout": safe_stdout,
                "stderr": stderr,
                "truncated": truncated
            }))
        }
        Ok(Err(e)) => Ok(serde_json::json!({
            "status": "error",
            "host": hostname,
            "command": command,
            "error": format!("Failed to execute: {}", e)
        })),
        Err(_) => Ok(serde_json::json!({
            "status": "error",
            "host": hostname,
            "command": command,
            "error": format!("Timeout after {}s", timeout_secs)
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_shell_exec_success() {
        let result = run_shell_exec("echo 'hello world'", 5).await.unwrap();
        assert_eq!(result["status"], "success");
        assert_eq!(result["exit_code"], 0);
        assert_eq!(result["stdout"], "hello world\n");
        assert!(!result["truncated"].as_bool().unwrap_or(false));
        assert!(!result["host"].as_str().unwrap_or("").is_empty());
    }

    #[tokio::test]
    async fn test_shell_exec_timeout() {
        // Sleep for 2 seconds but timeout after 1 second
        let result = run_shell_exec("sleep 2", 1).await.unwrap();
        assert_eq!(result["status"], "error");
        assert!(result["error"].as_str().unwrap_or("").contains("Timeout"));
        assert_eq!(result["error"].as_str().unwrap_or(""), "Timeout after 1s");
    }

    #[tokio::test]
    async fn test_shell_exec_empty_command() {
        let result = run_shell_exec("", 5).await.unwrap();
        assert_eq!(result["status"], "error");
        assert_eq!(result["error"], "No command provided");
        assert!(!result["host"].as_str().unwrap_or("").is_empty());

        // Test with whitespace-only command
        let result = run_shell_exec("   ", 5).await.unwrap();
        assert_eq!(result["status"], "error");
        assert_eq!(result["error"], "No command provided");
    }

    #[tokio::test]
    async fn test_shell_exec_captures_stdout() {
        // Test that stdout is properly captured and included in response
        let result = run_shell_exec("echo 'test output'", 5).await.unwrap();
        assert_eq!(result["status"], "success");
        assert!(result["stdout"].is_string());
        assert_eq!(result["stdout"], "test output\n");
        assert_eq!(result["exit_code"], 0);
    }

    #[tokio::test]
    async fn test_shell_exec_captures_stderr() {
        // Test that stderr is captured separately from stdout
        let result = run_shell_exec("echo 'error message' >&2", 5).await.unwrap();
        assert_eq!(result["status"], "success"); // sh -c with >&2 still exits 0
        assert!(result["stderr"].is_string());
        assert_eq!(result["stderr"], "error message\n");
        assert_eq!(result["stdout"], ""); // stdout should be empty
    }

    #[tokio::test]
    async fn test_shell_exec_large_output() {
        // Test with output >1KB (2048 bytes)
        let large_input = "a".repeat(2048);
        let cmd = format!("echo '{}'", large_input);
        let result = run_shell_exec(&cmd, 5).await.unwrap();
        assert_eq!(result["status"], "success");
        // Verify output is captured (echo adds newline)
        assert!(result["stdout"].as_str().unwrap_or("").len() > 1000);
        // Should not be truncated (under 50KB limit)
        assert!(!result["truncated"].as_bool().unwrap_or(false));
    }

    #[tokio::test]
    async fn test_shell_exec_special_chars() {
        // Test command with special characters in arguments
        let result = run_shell_exec("echo 'hello!@#$%^&*()'", 5).await.unwrap();
        assert_eq!(result["status"], "success");
        assert_eq!(result["stdout"], "hello!@#$%^&*()\n");

        // Test with quotes
        let result = run_shell_exec("echo \"double 'quotes'\"", 5).await.unwrap();
        assert_eq!(result["status"], "success");
        assert_eq!(result["stdout"], "double 'quotes'\n");
    }
}
