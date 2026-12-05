//! CLI integration tests
//!
//! Tests for the actual compiled binary (not cargo run).
//! These tests verify the release build works correctly.
//!
//! NOTE: These tests require the release binary to be built first.
//! Run with: `cargo build --release` then `cargo test`

use std::path::Path;
use std::process::Command;

/// Path to the release binary
const RELEASE_BIN: &str = "./target/release/sov-cli";

/// Check if release binary exists
fn binary_exists() -> bool {
    Path::new(RELEASE_BIN).exists()
}

/// Test CLI version flag
///
/// Verifies:
/// - Binary executes successfully
/// - stdout starts with "sov-cli"
/// - Exit code is 0
#[test]
fn test_cli_version_flag() {
    if !binary_exists() {
        eprintln!("Release binary not found at {}. Skipping test.", RELEASE_BIN);
        eprintln!("Build with: cargo build --release");
        return;
    }

    let output = Command::new(RELEASE_BIN)
        .arg("--version")
        .output()
        .expect("Failed to execute sov-cli --version");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Exit code should be 0
    assert!(
        output.status.success(),
        "--version should succeed with exit code 0\nstdout: {}\nstderr: {}",
        stdout,
        String::from_utf8_lossy(&output.stderr)
    );

    // stdout should start with "sov-cli"
    assert!(
        stdout.starts_with("sov-cli"),
        "Version output should start with 'sov-cli', got: {}",
        stdout
    );
}

/// Test CLI help flag
///
/// Verifies:
/// - Binary executes successfully
/// - Output contains "Sovereign CLI"
/// - Exit code is 0
#[test]
fn test_cli_help_flag() {
    if !binary_exists() {
        eprintln!("Release binary not found at {}. Skipping test.", RELEASE_BIN);
        eprintln!("Build with: cargo build --release");
        return;
    }

    let output = Command::new(RELEASE_BIN)
        .arg("--help")
        .output()
        .expect("Failed to execute sov-cli --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Exit code should be 0
    assert!(
        output.status.success(),
        "--help should succeed with exit code 0\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Combined output (help should be in stdout, but check both)
    let combined = format!("{}{}", stdout, stderr);

    // Should contain "Sovereign CLI"
    assert!(
        combined.contains("Sovereign CLI"),
        "Help output should contain 'Sovereign CLI'\nFull output:\n{}",
        combined
    );
}

/// Test doctor subcommand help
///
/// Verifies:
/// - Binary executes `doctor --help` successfully
/// - Output mentions "health" or "check"
/// - Exit code is 0
#[test]
fn test_cli_doctor_help() {
    if !binary_exists() {
        eprintln!("Release binary not found at {}. Skipping test.", RELEASE_BIN);
        eprintln!("Build with: cargo build --release");
        return;
    }

    let output = Command::new(RELEASE_BIN)
        .args(["doctor", "--help"])
        .output()
        .expect("Failed to execute sov-cli doctor --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Exit code should be 0
    assert!(
        output.status.success(),
        "doctor --help should succeed with exit code 0\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Combined output
    let combined = format!("{}{}", stdout, stderr);

    // Should mention "health" or "check"
    let has_health_or_check = combined.to_lowercase().contains("health")
        || combined.to_lowercase().contains("check");

    assert!(
        has_health_or_check,
        "doctor --help should mention 'health' or 'check'\nFull output:\n{}",
        combined
    );
}
