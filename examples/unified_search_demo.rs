//! Unified Search Demo Example
//!
//! This example demonstrates how to use the unified_search tool that combines
//! multiple search backends with advanced features like rate limiting, retries,
//! and result filtering.
//!
//! The unified_search tool provides:
//! - Web search through SearXNG with timeout handling
//! - Structured JSON output with status and metadata
//! - Automatic error handling for network issues
//! - Configurable search depth (shallow/balanced/deep)
//!
//! Usage:
//!   cargo run --example unified_search_demo

use std::process::Command;

fn main() {
    // Example 1: Basic search with default balanced depth
    println!("=== Example 1: Basic search (balanced depth, 15 results) ===");
    let output = Command::new("cargo")
        .args(["run", "--", "search", "rust async await"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli search");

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
    println!("Query: rust async await");
    println!("Depth: balanced (default)");
    println!("Output:\n{}\n", stdout);
    if !stderr.is_empty() {
        println!("Stderr:\n{}\n", stderr);
    }

    // Example 2: Shallow search for quick results (5 results)
    println!("=== Example 2: Shallow search (5 results) ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "search",
            "tokio runtime",
            "--depth",
            "shallow",
        ])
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
    println!("Query: tokio runtime");
    println!("Depth: shallow (5 results max)");
    println!("Output:\n{}\n", stdout);

    // Example 3: Deep search for comprehensive results (30 results)
    println!("=== Example 3: Deep search (30 results) ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "search",
            "machine learning frameworks",
            "--depth",
            "deep",
        ])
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
    println!("Query: machine learning frameworks");
    println!("Depth: deep (30 results max)");
    println!("Output:\n{}\n", stdout);

    // Example 4: Parse JSON output programmatically
    println!("=== Example 4: Parse structured JSON output ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "search",
            "rust compiler",
            "--output",
            "json",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli search");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        match serde_json::from_str::<serde_json::Value>(&stdout) {
            Ok(json) => {
                println!("Successfully parsed JSON response:");
                println!("  Status: {:?}", json.get("status"));
                println!("  Query: {:?}", json.get("query"));
                println!("  Depth: {:?}", json.get("depth"));
                println!("  Host: {:?}", json.get("host"));
                println!("  Result count: {:?}", json.get("count"));

                // Display individual results
                if let Some(results) = json.get("results").and_then(|r| r.as_array()) {
                    println!("\n  Top 3 results:");
                    for (i, result) in results.iter().take(3).enumerate() {
                        println!("    [{}] Title: {:?}", i + 1, result.get("title"));
                        println!("        URL: {:?}", result.get("url"));
                        println!("        Snippet: {:?}", result.get("snippet"));
                        println!();
                    }
                }
            }
            Err(e) => {
                println!("Failed to parse JSON: {}", e);
                println!("Raw output:\n{}", stdout);
            }
        }
    } else {
        println!("Command failed with status: {:?}", output.status);
    }

    // Example 5: Handling rate limiting and retries
    println!("=== Example 5: Rate limiting demonstration ===");
    println!("Note: unified_search handles timeouts automatically (20s limit)");
    println!("If the SearXNG endpoint is slow or unreachable, the search");
    println!("will return an error message instead of hanging indefinitely.\n");

    let output = Command::new("cargo")
        .args(["run", "--", "search", "quantum computing", "--depth", "balanced"])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli search");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Check if output contains error indicators
    if stdout.contains("error") || stdout.contains("timed out") || !output.status.success() {
        println!("Search encountered an issue (this is expected if SearXNG is unavailable):");
        if !stdout.is_empty() {
            println!("Output: {}", stdout);
        }
        if !stderr.is_empty() {
            println!("Stderr: {}", stderr);
        }
    } else {
        println!("Search completed successfully:");
        println!("{}\n", stdout);
    }

    // Example 6: Filtering results by source type
    println!("=== Example 6: Result filtering and display ===");
    println!("The unified_search tool returns structured results that can be");
    println!("filtered by source type (web, local, etc.) when multiple backends");
    println!("are configured. Currently, the tool uses web search as the primary");
    println!("backend through SearXNG.\n");

    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "search",
            "rust web framework",
            "--output",
            "json",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli search");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(results) = json.get("results").and_then(|r| r.as_array()) {
                println!("Filtering results by URL patterns:");

                // Count results by domain
                let mut github_count = 0;
                let mut docs_count = 0;
                let mut blog_count = 0;

                for result in results {
                    if let Some(url) = result.get("url").and_then(|u| u.as_str()) {
                        if url.contains("github.com") {
                            github_count += 1;
                        } else if url.contains("docs.rs") || url.contains("rust-lang.org") {
                            docs_count += 1;
                        } else if url.contains("blog") || url.contains("medium") || url.contains("dev.to") {
                            blog_count += 1;
                        }
                    }
                }

                println!("  GitHub repositories: {}", github_count);
                println!("  Documentation sites: {}", docs_count);
                println!("  Blog posts: {}", blog_count);
                println!("  Other: {}", results.len() - github_count - docs_count - blog_count);
            }
        }
    }

    println!("\n=== Demo completed ===");
    println!("Key takeaways:");
    println!("  - unified_search provides web search through SearXNG");
    println!("  - Depth controls result count: shallow=5, balanced=15, deep=30");
    println!("  - Automatic timeout handling prevents hanging (20s limit)");
    println!("  - Structured JSON output enables programmatic processing");
    println!("  - Error handling provides clear messages for network issues");
}

// Verified: compiles with sov-cli v2.1.0
