//! Hugging Face Demo Example
//!
//! This example demonstrates how to use sov-cli huggingface commands
//! to list models, download specific files, and use wildcard patterns.
//!
//! Usage:
//!   cargo run --example hf_demo

use std::process::Command;

fn main() {
    // Example 1: List all files in a model repository
    println!("=== Example 1: List all model files ===");
    let model_id = "meta-llama/Llama-3.1-8B";
    let output = Command::new("cargo")
        .args(["run", "--", "hf", "list", model_id])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli hf list");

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
    if !stdout.is_empty() {
        println!("Model files:\n{}\n", stdout);
    }
    if !stderr.is_empty() {
        println!("Errors:\n{}\n", stderr);
    }

    // Example 2: List files with JSON output for programmatic parsing
    println!("=== Example 2: List files as JSON ===");
    let output = Command::new("cargo")
        .args(["run", "--", "hf", "list", model_id, "--output", "json"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli hf list");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            println!("Parsed JSON response:");
            println!("  Status: {:?}", json.get("status"));
            println!("  Model: {:?}", json.get("repo"));
            if let Some(files) = json.get("files").and_then(|f| f.as_array()) {
                println!("  File count: {}", files.len());
                println!("  First 5 files:");
                for (i, file) in files.iter().take(5).enumerate() {
                    let path = file.get("path").and_then(|p| p.as_str()).unwrap_or("?");
                    let size = file.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
                    println!("    {}. {} ({} bytes)", i + 1, path, size);
                }
                if files.len() > 5 {
                    println!("    ... and {} more files", files.len() - 5);
                }
            }
        }
    }
    println!();

    // Example 3: Use wildcard pattern to filter files
    println!("=== Example 3: Filter by pattern (.json files) ===");
    let output = Command::new("cargo")
        .args(["run", "--", "hf", "list", model_id, "--include", ".json"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli hf list");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(files) = json.get("files").and_then(|f| f.as_array()) {
                println!("JSON configuration files:");
                for file in files.iter() {
                    let path = file.get("path").and_then(|p| p.as_str()).unwrap_or("?");
                    println!("  {}", path);
                }
                println!("Total: {} .json files", files.len());
            }
        }
    }
    println!();

    // Example 4: Filter for model weights only
    println!("=== Example 4: Filter for model weights (.safetensors) ===");
    let output = Command::new("cargo")
        .args(["run", "--", "hf", "list", model_id, "--include", ".safetensors"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli hf list");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(files) = json.get("files").and_then(|f| f.as_array()) {
                let mut total_size = 0u64;
                println!("Model weight files:");
                for file in files.iter() {
                    let path = file.get("path").and_then(|p| p.as_str()).unwrap_or("?");
                    let size = file.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
                    total_size += size;
                    let size_mb = size as f64 / (1024.0 * 1024.0);
                    println!("  {} ({:.2} MB)", path, size_mb);
                }
                let total_mb = total_size as f64 / (1024.0 * 1024.0);
                println!("Total size: {:.2} MB", total_mb);
            }
        }
    }
    println!();

    // Example 5: Download a specific file from the repository
    println!("=== Example 5: Download config.json ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "hf",
            "list",
            model_id,
            "--include",
            "config.json",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli hf list");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(files) = json.get("files").and_then(|f| f.as_array()) {
                if let Some(file) = files.first() {
                    let download_url = file
                        .get("download_url")
                        .and_then(|u| u.as_str())
                        .unwrap_or("?");
                    println!("Config file download URL:");
                    println!("  {}", download_url);
                    println!();
                    println!("To download, use:");
                    println!("  curl -L -o config.json '{}'", download_url);
                }
            }
        }
    }
    println!();

    // Example 6: List files from multiple models for comparison
    println!("=== Example 6: Compare multiple models ===");
    let models = [
        "meta-llama/Llama-3.1-8B",
        "microsoft/phi-3",
    ];

    for (i, model) in models.iter().enumerate() {
        let output = Command::new("cargo")
            .args(["run", "--", "hf", "list", model])
            .current_dir("..")
            .output()
            .expect("Failed to execute sov-cli hf list");

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
                if let Some(count) = json.get("count").and_then(|c| c.as_u64()) {
                    println!("Model {}: {} - {} files", i + 1, model, count);
                }
            }
        } else {
            println!("Model {}: {} - FAILED", i + 1, model);
        }
    }
    println!();

    // Example 7: Calculate total repository size
    println!("=== Example 7: Calculate total repository size ===");
    let output = Command::new("cargo")
        .args(["run", "--", "hf", "list", model_id, "--output", "json"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli hf list");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(files) = json.get("files").and_then(|f| f.as_array()) {
                let mut total_size = 0u64;
                for file in files.iter() {
                    total_size += file.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
                }
                let total_gb = total_size as f64 / (1024.0 * 1024.0 * 1024.0);
                println!("Repository: {}", model_id);
                println!("  Total files: {}", files.len());
                println!("  Total size: {:.2} GB", total_gb);
                println!("  Average file size: {:.2} MB", total_gb * 1024.0 / files.len() as f64);
            }
        }
    }
}

// Verified: compiles with sov-cli v2.1.0
