//! Config Setup Example
//!
//! This example demonstrates how to create, modify, and validate sov-cli
//! configuration files programmatically.
//!
//! Usage:
//!   cargo run --example config_setup

use std::path::PathBuf;
use std::process::Command;

fn main() {
    // Example 1: View current configuration
    println!("=== Example 1: View current config ===");
    let output = Command::new("cargo")
        .args(["run", "--", "config"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli config");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!("Current configuration:\n{}", stdout);
    println!();

    // Example 2: Set individual configuration values
    println!("=== Example 2: Set configuration values ===");

    // Set compute port
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "config",
            "--key",
            "compute_port",
            "--value",
            "8083",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to set compute_port");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!("Set compute_port: {}", stdout);

    // Set search URL
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "config",
            "--key",
            "search_url",
            "--value",
            "http://localhost:8889",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to set search_url");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!("Set search_url: {}", stdout);

    // Set request timeout
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "config",
            "--key",
            "request_timeout",
            "--value",
            "30",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to set request_timeout");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!("Set request_timeout: {}\n", stdout);

    // Example 3: Validate configuration
    println!("=== Example 3: Validate configuration ===");
    let output = Command::new("cargo")
        .args(["run", "--", "doctor"])
        .current_dir("..")
        .output()
        .expect("Failed to run sov-cli doctor");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    println!("Health check output:");
    println!("{}", stdout);
    if !stderr.is_empty() {
        println!("Stderr:\n{}", stderr);
    }
    println!();

    // Example 4: Using custom config file path
    println!("=== Example 4: Custom config file ===");
    let custom_config = PathBuf::from("/tmp/test-sov-cli.toml");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "--config",
            custom_config.to_str().unwrap(),
            "config",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to use custom config");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!("Using custom config at {}:", custom_config.display());
    println!("{}\n", stdout);

    // Example 5: Delete a configuration key
    println!("=== Example 5: Delete configuration key ===");
    let output = Command::new("cargo")
        .args(["run", "--", "config", "--delete", "vision_see_port"])
        .current_dir("..")
        .output()
        .expect("Failed to delete vision_see_port");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!("Deleted vision_see_port: {}", stdout);

    // Verify deletion
    let output = Command::new("cargo")
        .args(["run", "--", "config"])
        .current_dir("..")
        .output()
        .expect("Failed to view config");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!("\nUpdated configuration:\n{}", stdout);
}

// Verified: compiles with sov-cli v2.1.0
