//! Config Demo Example
//!
//! This example demonstrates how to use sov-cli config management commands
//! to get, set, and validate configuration values programmatically.
//!
//! Usage:
//!   cargo run --example config_demo

use std::process::Command;

fn main() {
    // Example 1: Get current configuration
    println!("=== Example 1: Get current configuration ===");
    let output = Command::new("cargo")
        .args(["run", "--", "config", "get"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli config get");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Current config:\n{}\n", stdout);

    // Example 2: Get specific configuration value
    println!("=== Example 2: Get specific config value ===");
    let output = Command::new("cargo")
        .args(["run", "--", "config", "get", "provider.default"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli config get");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Default provider:\n{}\n", stdout);

    // Example 3: Set a configuration value
    println!("=== Example 3: Set a configuration value ===");
    let output = Command::new("cargo")
        .args(["run", "--", "config", "set", "demo.timeout_seconds", "30"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli config set");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Set result:\n{}\n", stdout);

    // Example 4: Validate configuration
    println!("=== Example 4: Validate configuration ===");
    let output = Command::new("cargo")
        .args(["run", "--", "config", "validate"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli config validate");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    println!(
        "Status: {}",
        if output.status.success() {
            "VALID"
        } else {
            "INVALID"
        }
    );
    if !stdout.is_empty() {
        println!("Validation output:\n{}\n", stdout);
    }
    if !stderr.is_empty() {
        println!("Validation errors:\n{}\n", stderr);
    }

    // Example 5: Set multiple config values
    println!("=== Example 5: Set multiple configuration values ===");
    for (key, value) in [
        ("demo.max_results", "20"),
        ("demo.enable_cache", "true"),
        ("demo.retry_attempts", "3"),
    ] {
        let output = Command::new("cargo")
            .args(["run", "--", "config", "set", key, value])
            .current_dir("..")
            .output()
            .expect("Failed to execute sov-cli config set");

        if output.status.success() {
            println!("✓ Set {} = {}", key, value);
        } else {
            println!("✗ Failed to set {} = {}", key, value);
        }
    }
    println!();

    // Example 6: Get config as JSON
    println!("=== Example 6: Get config as JSON ===");
    let output = Command::new("cargo")
        .args(["run", "--", "config", "get", "--output", "json"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli config get");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            println!("Parsed JSON config:");
            if let Some(obj) = json.as_object() {
                for (key, value) in obj.iter().take(5) {
                    println!("  {}: {}", key, value);
                }
                if obj.len() > 5 {
                    println!("  ... ({} more entries)", obj.len() - 5);
                }
            }
        }
    }
}

// Verified: compiles with sov-cli v2.1.0
