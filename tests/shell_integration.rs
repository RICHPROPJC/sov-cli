//! Shell tool integration tests
//!
//! Tests for shell command execution via the `sov-cli act` command.
//! Verifies basic command execution, output capture, working directory,
//! timeout behavior, and error handling.

use assert_cmd::Command;
use serde_json::Value;

/// Test that basic shell commands execute successfully
#[test]
fn test_shell_basic_command_execution() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Test echo command
    cmd.arg("act").arg("echo 'hello world'");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Parse JSON response
    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    // Should report success
    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("success"),
        "echo command should succeed"
    );

    // Should include exit code 0
    assert_eq!(
        json.get("exit_code").and_then(|v| v.as_i64()),
        Some(0),
        "Should report exit code 0"
    );

    // Should capture stdout
    assert!(
        json.get("stdout").is_some(),
        "Response should include stdout field"
    );
}

/// Test that `true` command succeeds (exit code 0)
#[test]
fn test_shell_true_command_succeeds() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("act").arg("true");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("success"),
        "true command should succeed with status 'success'"
    );

    assert_eq!(
        json.get("exit_code").and_then(|v| v.as_i64()),
        Some(0),
        "true command should have exit code 0"
    );
}

/// Test that `false` command fails (exit code 1)
#[test]
fn test_shell_false_command_fails() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("act").arg("false");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("error"),
        "false command should fail with status 'error'"
    );

    assert_eq!(
        json.get("exit_code").and_then(|v| v.as_i64()),
        Some(1),
        "false command should have exit code 1"
    );
}

/// Test that stdout is captured correctly
#[test]
fn test_shell_stdout_capture() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("act").arg("echo 'test stdout output'");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("success"),
        "echo command should succeed"
    );

    // Verify stdout contains expected output
    let captured_stdout = json.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
    assert!(
        captured_stdout.contains("test stdout output"),
        "stdout should contain 'test stdout output', got: {}",
        captured_stdout
    );
}

/// Test that stderr is captured separately from stdout
#[test]
fn test_shell_stderr_capture() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Redirect message to stderr
    cmd.arg("act").arg("echo 'error message' >&2");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    // Command succeeds (sh -c with >&2 still exits 0)
    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("success"),
        "command should succeed"
    );

    // Verify stderr is captured
    let captured_stderr = json.get("stderr").and_then(|v| v.as_str()).unwrap_or("");
    assert!(
        captured_stderr.contains("error message"),
        "stderr should contain 'error message', got: {}",
        captured_stderr
    );
}

/// Test that working directory can be changed via cd
#[test]
fn test_shell_working_directory_handling() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Change to /tmp and check pwd
    cmd.arg("act")
        .arg("cd /tmp && pwd && echo 'working in tmp'");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("success"),
        "cd + pwd command should succeed"
    );

    // Verify the output shows we're in /tmp
    let captured = json.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
    assert!(
        captured.contains("/tmp"),
        "output should show /tmp directory, got: {}",
        captured
    );
}

/// Test timeout behavior with long-running command
#[test]
fn test_shell_timeout_behavior() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Sleep for 10 seconds with a 2-second timeout - should timeout
    cmd.arg("--timeout").arg("2").arg("act").arg("sleep 10");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    // Should report error due to timeout
    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("error"),
        "long-running sleep command should timeout and report error"
    );

    // Error message should mention timeout
    if let Some(error) = json.get("error").and_then(|v| v.as_str()) {
        assert!(
            error.to_lowercase().contains("timeout"),
            "error should mention timeout, got: {}",
            error
        );
    }
}

/// Test handling of invalid/nonexistent commands
#[test]
fn test_shell_invalid_command_handling() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Use a command that doesn't exist
    cmd.arg("act").arg("nonexistent_command_xyz123");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    // Should report error
    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("error"),
        "nonexistent command should fail"
    );

    // Should have non-zero exit code
    let exit_code = json.get("exit_code").and_then(|v| v.as_i64()).unwrap_or(-2);
    assert!(
        exit_code != 0,
        "nonexistent command should have non-zero exit code, got: {}",
        exit_code
    );

    // No panic indicators
    assert!(
        !stdout.contains("panicked")
            && !stdout.contains("stack backtrace")
            && !stderr.contains("panicked")
            && !stderr.contains("stack backtrace"),
        "invalid command should not panic\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );
}

/// Test handling of empty command
#[test]
fn test_shell_empty_command_handling() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Empty command
    cmd.arg("act").arg("");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    // Should report error
    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("error"),
        "empty command should fail"
    );

    // Error should mention no command provided
    if let Some(error) = json.get("error").and_then(|v| v.as_str()) {
        assert!(
            error.to_lowercase().contains("no command")
                || error.to_lowercase().contains("command"),
            "error should mention empty command, got: {}",
            error
        );
    }
}

/// Test that hostname is included in response
#[test]
fn test_shell_hostname_included() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("act").arg("echo 'test'");

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    // Should include host field
    assert!(
        json.get("host").is_some(),
        "response should include 'host' field"
    );

    // Host should not be empty
    let host = json.get("host").and_then(|v| v.as_str()).unwrap_or("");
    assert!(
        !host.is_empty(),
        "hostname should not be empty"
    );
}

/// Test that command is echoed back in response
#[test]
fn test_shell_command_echoed() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    let test_command = "echo 'test echo'";
    cmd.arg("act").arg(test_command);

    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    // Should include command field with the executed command
    let echoed_command = json.get("command").and_then(|v| v.as_str()).unwrap_or("");
    assert!(
        echoed_command.contains("echo") || echoed_command.contains("test"),
        "command field should echo the executed command, got: {}",
        echoed_command
    );
}
