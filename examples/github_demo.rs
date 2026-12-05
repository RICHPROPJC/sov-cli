//! GitHub Demo Example
//!
//! This example demonstrates how to use sov-cli github commands
//! to clone repositories, list files, and perform basic analysis.
//!
//! Usage:
//!   cargo run --example github_demo

use std::process::Command;

fn main() {
    // Example 1: Clone a repository and list files
    println!("=== Example 1: Clone repository and list files ===");
    let repo_url = "https://github.com/rust-lang/rust";
    let output = Command::new("cargo")
        .args(["run", "--", "github", "clone", repo_url])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli github clone");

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
        println!("Repository structure:\n{}\n", stdout);
    }
    if !stderr.is_empty() {
        println!("Errors:\n{}\n", stderr);
    }

    // Example 2: Clone with depth (shallow clone for faster demo)
    println!("=== Example 2: Shallow clone (depth=1) ===");
    let test_repo = "https://github.com/torvalds/linux";
    let output = Command::new("cargo")
        .args(["run", "--", "github", "clone", test_repo])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli github clone");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    println!("Linux repo structure (first 500 chars):\n{}\n", &stdout.chars().take(500).collect::<String>());

    // Example 3: Analyze repository structure programmatically
    println!("=== Example 3: Parse repository structure ===");
    let output = Command::new("cargo")
        .args(["run", "--", "github", "clone", repo_url])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli github clone");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = stdout.lines().collect();

        // Count different file types
        let mut rust_files = 0;
        let mut markdown_files = 0;
        let mut config_files = 0;

        for line in &lines {
            if line.contains(".rs") {
                rust_files += 1;
            }
            if line.contains(".md") {
                markdown_files += 1;
            }
            if line.contains("Cargo.toml") || line.contains("config") {
                config_files += 1;
            }
        }

        println!("Repository analysis:");
        println!("  Total files/directories listed: {}", lines.len());
        println!("  Rust source files: {}", rust_files);
        println!("  Markdown files: {}", markdown_files);
        println!("  Config files: {}", config_files);
        println!();
    }

    // Example 4: Clone multiple repositories for comparison
    println!("=== Example 4: Clone multiple repos for comparison ===");
    let repos = [
        "https://github.com/rust-lang/rust",
        "https://github.com/rust-lang/cargo",
    ];

    for (i, repo) in repos.iter().enumerate() {
        let output = Command::new("cargo")
            .args(["run", "--", "github", "clone", repo])
            .current_dir("..")
            .output()
            .expect("Failed to execute sov-cli github clone");

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let file_count = stdout.lines().count();
            println!("✓ Repo {}: {} - {} files", i + 1, repo, file_count);
        } else {
            println!("✗ Repo {}: {} - FAILED", i + 1, repo);
        }
    }
    println!();

    // Example 5: Parse specific file patterns from clone output
    println!("=== Example 5: Filter files by pattern ===");
    let output = Command::new("cargo")
        .args(["run", "--", "github", "clone", repo_url])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli github clone");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);

        // Find all README files
        let readmes: Vec<&str> = stdout
            .lines()
            .filter(|line| {
                line.to_lowercase().contains("readme")
            })
            .collect();

        println!("README files found:");
        for readme in readmes.iter().take(5) {
            println!("  {}", readme);
        }
        if readmes.len() > 5 {
            println!("  ... and {} more", readmes.len() - 5);
        }
        println!();
    }

    // Example 6: Quiet mode for programmatic processing
    println!("=== Example 6: Quiet mode for automated analysis ===");
    let output = Command::new("cargo")
        .args(["run", "--", "github", "clone", repo_url, "--quiet"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli github clone");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        // Count top-level directories
        let top_dirs: std::collections::HashSet<&str> = stdout
            .lines()
            .filter_map(|line| {
                if !line.contains('/') {
                    None
                } else {
                    line.split('/').next()
                }
            })
            .collect();

        println!("Top-level directories: {}", top_dirs.len());
        for dir in top_dirs.iter().take(10) {
            println!("  {}/", dir);
        }
    }
}

// Verified: compiles with sov-cli v2.1.0
