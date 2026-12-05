//! Compute Demo Example
//!
//! This example shows how to use the compute subcommand programmatically
//! to run LLM inference on a local model.
//!
//! Usage:
//!   cargo run --example compute_demo

use std::process::Command;

fn main() {
    // Example 1: Basic inference
    println!("=== Example 1: Basic LLM inference ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "compute",
            "Explain quantum entanglement in simple terms",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli compute");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Stdout:\n{}", stdout);
    if !stderr.is_empty() {
        println!("Stderr:\n{}", stderr);
    }
    println!();

    // Example 2: Code generation with structured prompt
    println!("=== Example 2: Code generation ===");
    let prompt = "Write a Rust function that calculates fibonacci numbers recursively";
    let output = Command::new("cargo")
        .args(["run", "--", "compute", prompt])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli compute");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Output:\n{}", stdout);
    println!();

    // Example 3: Using custom port (overrides config)
    println!("=== Example 3: Custom model port ===");
    let output = Command::new("cargo")
        .args(["run", "--", "compute", "What is 2 + 2?", "--port", "8083"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli compute");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Output:\n{}", stdout);
    println!();

    // Example 4: Streaming output (if --stream flag is supported)
    println!("=== Example 4: Parse JSON response ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "compute",
            "Count from 1 to 5",
            "--output",
            "json",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli compute");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            println!("Parsed JSON response:");
            println!("  Status: {:?}", json.get("status"));
            println!("  Response: {:?}", json.get("response"));
            println!("  Model port: {:?}", json.get("model_port"));
        }
    }
}

// Verified: compiles with sov-cli v2.1.0
