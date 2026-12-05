//! Local File Operations Demo
//!
//! This example demonstrates how to use sov-cli local tools for file operations.
//! Local tools are used for reading files and searching the local filesystem,
//! as opposed to remote tools like web, github, or huggingface.
//!
//! **When to use local vs remote tools:**
//! - Use local tools for files on your machine (read, search)
//! - Use web tools for URLs and online content
//! - Use github tools for repository operations
//! - Use huggingface tools for model downloads
//!
//! Usage:
//!   cargo run --example local_demo

use std::fs;
use std::process::Command;

fn main() {
    // Example 1: Reading a file from disk
    println!("=== Example 1: Reading a file from disk ===");
    println!("Use 'sov-cli read <path>' to read file contents.\n");

    // Create a temporary file for demonstration
    let temp_file = "/tmp/sov_local_demo_test.txt";
    let demo_content = "Hello from sov-cli!\n\
        This is a demonstration of local file operations.\n\
        The local tool reads files from your filesystem.";

    if let Err(e) = fs::write(temp_file, demo_content) {
        println!("Failed to create demo file: {}\n", e);
    } else {
        println!("Created demo file: {}", temp_file);

        let output = Command::new("cargo")
            .args(["run", "--", "read", temp_file])
            .current_dir("..")
            .output()
            .expect("Failed to execute sov-cli read");

        let stdout = String::from_utf8_lossy(&output.stdout);
        println!(
            "Status: {}",
            if output.status.success() {
                "SUCCESS"
            } else {
                "FAILED"
            }
        );
        println!("File content:\n{}\n", stdout);

        // Clean up
        let _ = fs::remove_file(temp_file);
    }

    // Example 2: Reading a configuration file
    println!("=== Example 2: Reading configuration file ===");
    println!("Local tools are ideal for reading config files like Cargo.toml:\n");

    let output = Command::new("cargo")
        .args(["run", "--", "read", "Cargo.toml"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli read");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        // Parse JSON response to show metadata
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            println!("File metadata:");
            println!("  Status: {}", json["status"]);
            println!("  Path: {}", json["path"]);
            println!("  Size: {} bytes", json["size_bytes"]);
            println!("  Truncated: {}", json["truncated"]);

            if let Some(content) = json["content"].as_str() {
                let lines: Vec<&str> = content.lines().take(10).collect();
                println!("\nFirst 10 lines of Cargo.toml:");
                for line in lines {
                    println!("  {}", line);
                }
                if content.lines().count() > 10 {
                    println!("  ... ({} more lines)", content.lines().count() - 10);
                }
            }
        }
    }
    println!();

    // Example 3: Handling missing files
    println!("=== Example 3: Handling missing files ===");
    println!("Local tools handle missing files gracefully:\n");

    let output = Command::new("cargo")
        .args(["run", "--", "read", "/tmp/nonexistent_file_xyz123.txt"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli read");

    let stdout = String::from_utf8_lossy(&output.stdout);
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
        println!("Error response:");
        println!("  Status: {}", json["status"]);
        println!("  Path: {}", json["path"]);
        println!("  Error: {}", json["error"].as_str().unwrap_or("unknown"));
    }
    println!();

    // Example 4: Searching local filesystem
    println!("=== Example 4: Searching local filesystem ===");
    println!("Use 'sov-cli search' with local paths to find files.\n");
    println!("Note: Local search uses ripgrep (rg) or find as fallback.\n");

    println!("Searching for 'Cargo.toml' files in /home...");
    let output = Command::new("cargo")
        .args(["run", "--", "search", "Cargo.toml", "--depth", "shallow"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli search");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(results) = json["results"].as_array() {
                println!("Found {} Cargo.toml files:", results.len());
                for (i, result) in results.iter().take(5).enumerate() {
                    if let Some(path) = result.get("path").and_then(|p| p.as_str()) {
                        println!("  {}. {}", i + 1, path);
                    }
                }
                if results.len() > 5 {
                    println!("  ... and {} more", results.len() - 5);
                }
            }
        }
    }
    println!();

    // Example 5: Detecting URL vs local path
    println!("=== Example 5: Automatic URL vs path detection ===");
    println!("sov-cli automatically detects whether input is a URL or local path.\n");
    println!("  - Paths starting with http:// or https:// → web tool\n");
    println!("  - All other inputs → local tool\n");

    let test_cases = vec![
        ("https://example.com", "web tool (URL)"),
        ("/tmp/file.txt", "local tool (path)"),
        ("./relative/path.md", "local tool (relative path)"),
        ("http://api.example.com/data", "web tool (URL)"),
    ];

    println!("Detection examples:");
    for (input, expected) in test_cases {
        println!("  \"{}\" → {}", input, expected);
    }
    println!();

    // Example 6: File size limits and truncation
    println!("=== Example 6: Large file handling ===");
    println!("Local tools truncate files larger than 100KB for performance.\n");

    let output = Command::new("cargo")
        .args(["run", "--", "read", "src/tools/local.rs"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli read");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            println!("local.rs metadata:");
            println!("  Status: {}", json["status"]);
            println!("  Size: {} bytes", json["size_bytes"]);
            println!("  Truncated: {}", json["truncated"]);
            if json["truncated"] == true {
                println!("  Note: Content was truncated at 100KB");
            }
        }
    }
    println!();

    // Example 7: Error handling for permission issues
    println!("=== Example 7: Permission and error handling ===");
    println!("Local tools handle various error conditions:\n");
    println!("  - File not found → Returns error status with 'File not found'\n");
    println!("  - Permission denied → Returns error with system message\n");
    println!("  - Binary files → Detected and marked as '[binary or unreadable]'\n");

    // Try reading a binary file (common binary location)
    let binary_paths = vec![
        "/bin/ls",
        "/usr/bin/bash",
        "/bin/cat",
    ];

    for path in binary_paths {
        if std::path::Path::new(path).exists() {
            println!("Attempting to read binary file: {}", path);
            let output = Command::new("cargo")
                .args(["run", "--", "read", path])
                .current_dir("..")
                .output()
                .expect("Failed to execute sov-cli read");

            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
                println!("  Status: {}", json["status"]);
                if let Some(content) = json["content"].as_str() {
                    if content.contains("[binary or unreadable]") {
                        println!("  Result: Binary file detected and handled safely\n");
                    }
                }
            }
            break;
        }
    }

    println!("=== Demo Complete ===");
    println!("\nKey takeaways:");
    println!("  • Use 'sov-cli read <path>' for local files");
    println!("  • Local tools automatically detect URLs vs paths");
    println!("  • Errors are handled gracefully with clear status messages");
    println!("  • Large files (>100KB) are truncated for performance");
    println!("  • Binary files are detected and handled safely");
}

// Verified: compiles with sov-cli v2.1.0
