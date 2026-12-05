//! Error-recovery integration tests for CLI
//!
//! Tests that verify CLI errors are user-friendly and don't panic/stack trace

use assert_cmd::Command;
use serde_json::Value;

/// Test that `sov-cli compute` with unreachable port shows user-friendly error
#[test]
fn test_compute_unreachable_port_friendly_error() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Use a port that's unlikely to be in use
    cmd.arg("compute").arg("test").arg("--port").arg("65432"); // Unreachable port

    // Get output for detailed checks
    let output = cmd.output().expect("Failed to execute compute command");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Parse JSON response
    let json: Value = serde_json::from_str(&stdout).expect("Output should be valid JSON");

    // Verify error status is reported
    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("error"),
        "Compute command should report error status for unreachable port"
    );

    // Verify error field exists and is descriptive
    assert!(
        json.get("error").is_some(),
        "Response should contain error field"
    );

    // No panic indicators
    assert!(
        !stdout.contains("panicked")
            && !stdout.contains("stack backtrace")
            && !stderr.contains("panicked")
            && !stderr.contains("stack backtrace"),
        "Error output should not contain panic or stack trace\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Error should mention connection or port issue
    let error_msg = json.get("error").and_then(|v| v.as_str()).unwrap_or("");
    assert!(
        error_msg.to_lowercase().contains("connection")
            || error_msg.to_lowercase().contains("failed")
            || error_msg.to_lowercase().contains("error"),
        "Error message should describe the connection issue: {}",
        error_msg
    );
}

/// Test that `sov-cli vision` with nonexistent path shows clear file-not-found error
#[test]
fn test_vision_nonexistent_file_clear_error() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Use a path that definitely doesn't exist
    let nonexistent_path = "/tmp/nonexistent_test_file_xyz123_456.png";

    cmd.arg("vision")
        .arg(nonexistent_path)
        .arg("--mode")
        .arg("see");

    // Get output
    let output = cmd.output().expect("Failed to execute vision command");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should fail with non-zero exit code
    assert!(
        !output.status.success(),
        "Vision command should fail for nonexistent file"
    );

    // Combined output
    let combined = format!("{}{}", stdout, stderr);

    // No panic indicators
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Error should not contain panic or stack trace\nCombined output: {}",
        combined
    );

    // Should mention file or directory error
    assert!(
        combined.to_lowercase().contains("no such file")
            || combined.to_lowercase().contains("not found")
            || combined.to_lowercase().contains("file")
            || combined.to_lowercase().contains("directory"),
        "Error should mention file/path issue\nCombined output: {}",
        combined
    );
}

/// Test that `sov-cli read` with nonexistent file shows graceful error
#[test]
fn test_read_nonexistent_file_graceful_error() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    let nonexistent_file = "/tmp/nonexistent_read_test_xyz789.txt";

    cmd.arg("read").arg(nonexistent_file);

    // Get output
    let output = cmd.output().expect("Failed to execute read command");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Parse JSON response
    let json: Value = serde_json::from_str(&stdout).expect("Read output should be valid JSON");

    // Should report error
    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("error"),
        "Read command should report error status for nonexistent file"
    );

    // No panic/stack trace
    assert!(
        !stdout.contains("panicked")
            && !stdout.contains("stack backtrace")
            && !stderr.contains("panicked")
            && !stderr.contains("stack backtrace"),
        "Error should not contain panic or stack trace\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Should mention "File not found" or similar
    if let Some(error) = json.get("error").and_then(|v| v.as_str()) {
        assert!(
            error.contains("File not found") || error.to_lowercase().contains("not found"),
            "Error should mention file not found: {}",
            error
        );
    }
}

/// Test that `sov-cli act` with failing command reports error in JSON
#[test]
fn test_act_exit_one_reports_error() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Use a command that exits with code 1
    cmd.arg("act").arg("exit 1");

    // Get output
    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Parse JSON response
    let json: Value = serde_json::from_str(&stdout).expect("Act output should be valid JSON");

    // Should report error status
    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("error"),
        "Act command should report error status for exit code 1"
    );

    // Should include exit_code field
    assert_eq!(
        json.get("exit_code").and_then(|v| v.as_i64()),
        Some(1),
        "Should report exit code 1"
    );

    // No panic
    assert!(
        !stdout.contains("panicked")
            && !stdout.contains("stack backtrace")
            && !stderr.contains("panicked")
            && !stderr.contains("stack backtrace"),
        "Act command should not panic on non-zero exit\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );
}

/// Test that `sov-cli act` with successful command works correctly
#[test]
fn test_act_success_command_works() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Use a simple successful command
    cmd.arg("act").arg("echo 'test output'");

    // Get output
    let output = cmd.output().expect("Failed to execute act command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Parse JSON response
    let json: Value = serde_json::from_str(&stdout).expect("Act output should be valid JSON");

    // Should report success
    assert_eq!(
        json.get("status").and_then(|v| v.as_str()),
        Some("success"),
        "Act command should report success for successful command"
    );

    // Should include exit_code 0
    assert_eq!(
        json.get("exit_code").and_then(|v| v.as_i64()),
        Some(0),
        "Should report exit code 0"
    );
}

/// Test that invalid CLI arguments produce clear error (not panic)
#[test]
fn test_invalid_arguments_clear_error() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Use an invalid flag
    cmd.arg("--nonexistent-flag-xyz");

    // Get output
    let output = cmd.output().expect("Failed to execute with invalid args");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should be a parse error from clap, not panic
    // (clap outputs to stderr for argument parsing errors)
    assert!(
        !stderr.contains("panicked")
            && !stderr.contains("stack backtrace")
            && !stdout.contains("panicked")
            && !stdout.contains("stack backtrace"),
        "Invalid args should produce parse error, not panic\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Should mention the invalid flag or unknown argument
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        combined.contains("unexpected")
            || combined.contains("unknown")
            || combined.contains("flag")
            || combined.contains("argument"),
        "Error should mention invalid argument\nCombined output: {}",
        combined
    );
}
