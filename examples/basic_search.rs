//! Basic Search Example
//!
//! This example demonstrates how to use sov-cli search to perform web queries
//! and parse the output programmatically.
//!
//! Usage:
//!   cargo run --example basic_search

use std::process::Command;

fn main() {
    // Example 1: Basic search with default (balanced) depth
    println!("=== Example 1: Basic search ===");
    let output = Command::new("cargo")
        .args(["run", "--", "search", "rust programming"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli search");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Output:\n{}\n", stdout);

    // Example 2: Deep search for more results
    println!("=== Example 2: Deep search (30 results) ===");
    let output = Command::new("cargo")
        .args(["run", "--", "search", "machine learning", "--depth", "deep"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli search");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Output:\n{}\n", stdout);

    // Example 3: Shallow search for quick results
    println!("=== Example 3: Shallow search (5 results) ===");
    let output = Command::new("cargo")
        .args(["run", "--", "search", "rust async", "--depth", "shallow"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli search");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Output:\n{}\n", stdout);

    // Example 4: Parse JSON output programmatically
    println!("=== Example 4: Parse JSON output ===");
    let output = Command::new("cargo")
        .args(["run", "--", "search", "tokio rust", "--output", "json"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli search");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            println!("Parsed JSON response:");
            println!("  Query: {:?}", json.get("query"));
            println!("  Depth: {:?}", json.get("depth"));
            if let Some(results) = json.get("results").and_then(|r| r.as_array()) {
                println!("  Results count: {}", results.len());
            }
        }
    }
}

// Verified: compiles with sov-cli v2.1.0
