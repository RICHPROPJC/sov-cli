//! Shell Demo Example
//!
//! This example demonstrates how to use sov-cli act command to execute
//! system shell commands programmatically with output capture and error handling.
//!
//! Usage:
//!   cargo run --example shell_demo
//!
//! SECURITY CONSIDERATIONS:
//! - Shell commands run with the same permissions as the sov-cli process
//! - Always validate and sanitize user input before passing to shell
//! - Avoid exposing raw shell output to untrusted users
//! - Be aware of command injection risks when using user-provided input
//! - Consider using rust's std::process::Command directly for safer alternatives

use std::process::Command;

fn main() {
    // Example 1: Running simple commands
    println!("=== Example 1: Simple commands ===");
    for cmd in ["echo 'Hello, World!'", "date", "whoami"] {
        println!("Running: {}", cmd);
        let output = Command::new("cargo")
            .args(["run", "--quiet", "--", "act", cmd])
            .output()
            .expect("Failed to execute sov-cli act");

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        println!(
            "Status: {}",
            if output.status.success() { "SUCCESS" } else { "FAILED" }
        );
        if !stdout.is_empty() {
            println!("Output: {}", stdout.trim());
        }
        if !stderr.is_empty() {
            println!("Stderr: {}", stderr.trim());
        }
        println!();
    }

    // Example 2: Capturing stdout/stderr output separately
    println!("=== Example 2: Capturing stdout and stderr ===");
    let output = Command::new("cargo")
        .args(["run", "--quiet", "--", "act", "echo 'stdout' && echo 'stderr' >&2"])
        .output()
        .expect("Failed to execute sov-cli act");

    if output.status.success() {
        println!("Stdout: {}", String::from_utf8_lossy(&output.stdout).trim());
        println!("Stderr: {}", String::from_utf8_lossy(&output.stderr).trim());
    }
    println!();

    // Example 3: Setting working directory and running commands
    println!("=== Example 3: Working directory operations ===");
    let commands = ["pwd", "ls -1 | head -3", "echo $HOME"];
    for cmd in commands {
        println!("Running: {}", cmd);
        let output = Command::new("cargo")
            .args(["run", "--quiet", "--", "act", cmd])
            .output()
            .expect("Failed to execute sov-cli act");

        let stdout = String::from_utf8_lossy(&output.stdout);
        if output.status.success() && !stdout.is_empty() {
            println!("Output: {}", stdout.trim());
        }
        println!();
    }

    // Example 4: Handling command timeouts and failures
    println!("=== Example 4: Timeouts and failures ===");
    println!("Running command that will timeout (sleep 10)...");
    let output = Command::new("cargo")
        .args(["run", "--quiet", "--", "act", "sleep 10"])
        .output()
        .expect("Failed to execute sov-cli act");

    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        println!("Command failed (timeout): {}", stdout.trim());
    }

    println!("Running command that fails (exit 42)...");
    let output = Command::new("cargo")
        .args(["run", "--quiet", "--", "act", "exit 42"])
        .output()
        .expect("Failed to execute sov-cli act");

    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            println!("Exit code: {:?}", json.get("exit_code"));
            println!("Status: {:?}", json.get("status"));
        }
    }
    println!();

    // Example 5: Piping and chaining commands
    println!("=== Example 5: Piping and chaining ===");
    for cmd in [
        "printf 'line1\\nline2\\nline3\\n' | grep line2",
        "cat /etc/os-release | grep -e '^ID=' | cut -d'=' -f2 | tr -d '\"'",
    ] {
        println!("Running: {}", cmd);
        let output = Command::new("cargo")
            .args(["run", "--quiet", "--", "act", cmd])
            .output()
            .expect("Failed to execute sov-cli act");

        let stdout = String::from_utf8_lossy(&output.stdout);
        if output.status.success() && !stdout.is_empty() {
            println!("Output: {}", stdout.trim());
        }
        println!();
    }

    // Example 6: Using environment variables with shell commands
    println!("=== Example 6: Environment variables ===");
    for cmd in [
        "TEST_VAR='hello' && echo $TEST_VAR",
        "env | grep -E '^(USER|HOME)=' | head -2",
    ] {
        println!("Running: {}", cmd);
        let output = Command::new("cargo")
            .args(["run", "--quiet", "--", "act", cmd])
            .output()
            .expect("Failed to execute sov-cli act");

        let stdout = String::from_utf8_lossy(&output.stdout);
        if output.status.success() && !stdout.is_empty() {
            println!("Output: {}", stdout.trim());
        }
        println!();
    }

    // Parse JSON output programmatically
    println!("=== Parse JSON output ===");
    let output = Command::new("cargo")
        .args(["run", "--quiet", "--", "act", "echo 'test'"])
        .output()
        .expect("Failed to execute sov-cli act");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            println!("Status: {:?}", json.get("status"));
            println!("Host: {:?}", json.get("host"));
            println!("Command: {:?}", json.get("command"));
            println!("Exit code: {:?}", json.get("exit_code"));
        }
    }
}

// Verified: compiles with sov-cli v2.1.0
