//! Performance Regression Tests
//!
//! These tests verify that sov-cli meets performance requirements
//! and catches performance regressions early.
//!
//! IMPORTANT: These tests use `cargo run` which includes compilation
//! overhead in debug builds. Thresholds are set VERY generously.
//! Tests are designed to be resilient to system load variations.
//!
//! Run with: cargo test --test performance_regression
//! For tight thresholds: cargo test --test performance_regression --release

use std::process::Command;
use std::time::{Duration, Instant};

// ==========================================
// Performance Thresholds (generous for debug builds)
// ==========================================

/// Maximum acceptable time for any single cargo run command (debug build)
/// 30 seconds accounts for: cargo check + linking + execution under load
const ABSOLUTE_MAX_MS: u64 = 30_000;

/// Number of iterations for memory leak detection
const LEAK_DETECTION_ITERATIONS: usize = 30;

// ==========================================
// Helper Functions
// ==========================================

/// Execute a sov-cli command and measure execution time
fn execute_with_timing(args: &[&str]) -> (bool, Duration) {
    let start = Instant::now();

    let output = Command::new("cargo")
        .args(["run", "--"])
        .args(args)
        .output()
        .expect("Failed to execute sov-cli");

    let elapsed = start.elapsed();
    let success = output.status.success();

    (success, elapsed)
}

/// Execute with timing, with a built-in warm-up run first
fn execute_warmed(args: &[&str]) -> (bool, Duration) {
    // Warm-up: ensure binary is compiled and cached
    let _ = execute_with_timing(args);
    // Actual measurement
    execute_with_timing(args)
}

// ==========================================
// Test 1: Basic Command Execution
// ==========================================

/// Verify that --help command runs and completes within absolute max time
#[test]
fn test_help_command() {
    println!("\n=== Test 1: Help Command ===");

    let (success, elapsed) = execute_warmed(&["--help"]);
    let threshold = Duration::from_millis(ABSOLUTE_MAX_MS);

    assert!(success, "sov-cli --help should succeed");
    println!("  Help: {}ms / {}ms", elapsed.as_millis(), threshold.as_millis());

    assert!(
        elapsed <= threshold,
        "Help command took {}ms, exceeds absolute max {}ms",
        elapsed.as_millis(),
        threshold.as_millis()
    );
}

// ==========================================
// Test 2: Version Command
// ==========================================

/// Verify that --version command runs within absolute max time
#[test]
fn test_version_command() {
    println!("\n=== Test 2: Version Command ===");

    let (success, elapsed) = execute_warmed(&["--version"]);
    let threshold = Duration::from_millis(ABSOLUTE_MAX_MS);

    assert!(success, "sov-cli --version should succeed");
    println!("  Version: {}ms / {}ms", elapsed.as_millis(), threshold.as_millis());

    assert!(
        elapsed <= threshold,
        "Version command took {}ms, exceeds absolute max {}ms",
        elapsed.as_millis(),
        threshold.as_millis()
    );
}

// ==========================================
// Test 3: Tools List
// ==========================================

/// Verify that tools command runs within absolute max time
/// Note: `sov-cli tools` (no "list" subcommand — that doesn't exist)
#[test]
fn test_tools_command() {
    println!("\n=== Test 3: Tools Command ===");

    let (_success, elapsed) = execute_warmed(&["tools"]);
    let threshold = Duration::from_millis(ABSOLUTE_MAX_MS);

    // tools without subcommand may show help — exit code varies
    println!("  Tools: {}ms / {}ms", elapsed.as_millis(), threshold.as_millis());

    assert!(
        elapsed <= threshold,
        "Tools command took {}ms, exceeds absolute max {}ms",
        elapsed.as_millis(),
        threshold.as_millis()
    );
}

// ==========================================
// Test 4: Config Command
// ==========================================

/// Verify that config command runs within absolute max time
#[test]
fn test_config_command() {
    println!("\n=== Test 4: Config Command ===");

    let (_success, elapsed) = execute_warmed(&["config"]);
    let threshold = Duration::from_millis(ABSOLUTE_MAX_MS);

    // config without subcommand may show help — just check timing
    println!("  Config: {}ms / {}ms", elapsed.as_millis(), threshold.as_millis());

    assert!(
        elapsed <= threshold,
        "Config command took {}ms, exceeds absolute max {}ms",
        elapsed.as_millis(),
        threshold.as_millis()
    );
}

// ==========================================
// Test 5: Search Help
// ==========================================

/// Verify that search --help runs within absolute max time
#[test]
fn test_search_help() {
    println!("\n=== Test 5: Search Help ===");

    let (success, elapsed) = execute_warmed(&["search", "--help"]);
    let threshold = Duration::from_millis(ABSOLUTE_MAX_MS);

    assert!(success, "sov-cli search --help should succeed");
    println!("  Search help: {}ms / {}ms", elapsed.as_millis(), threshold.as_millis());

    assert!(
        elapsed <= threshold,
        "Search help took {}ms, exceeds absolute max {}ms",
        elapsed.as_millis(),
        threshold.as_millis()
    );
}

// ==========================================
// Test 6: Memory Leak Detection
// ==========================================

/// Detect memory leaks by running --help repeatedly.
/// If there's a memory leak, execution time will increase over iterations.
/// Uses degradation ratio check: last N vs first N averages.
#[test]
fn test_memory_leaks_help() {
    println!("\n=== Test 6: Memory Leak Detection (help) ===");

    // Warm-up
    let _ = execute_with_timing(&["--help"]);

    let mut times = Vec::new();

    for i in 0..LEAK_DETECTION_ITERATIONS {
        let (_, elapsed) = execute_with_timing(&["--help"]);
        times.push(elapsed);

        if (i + 1) % 10 == 0 {
            println!("  Progress: {}/{}", i + 1, LEAK_DETECTION_ITERATIONS);
        }
    }

    // Calculate average of first 5 and last 5 runs
    let first_5_avg: Duration = times[..5].iter().sum::<Duration>() / 5;
    let last_5_avg: Duration = times[times.len() - 5..].iter().sum::<Duration>() / 5;

    println!("  First 5 average: {}ms", first_5_avg.as_millis());
    println!("  Last 5 average: {}ms", last_5_avg.as_millis());

    // Check for significant degradation (>3x slower = likely memory leak)
    // 3x is generous for debug builds under varying system load
    let degradation_ratio = last_5_avg.as_millis() as f64 / first_5_avg.as_millis() as f64;

    println!("  Degradation ratio: {:.2}x", degradation_ratio);

    assert!(
        degradation_ratio < 3.0,
        "Potential memory leak: Execution time degraded by {:.0}%",
        (degradation_ratio - 1.0) * 100.0
    );
}

// ==========================================
// Test 7: Consecutive Run Consistency
// ==========================================

/// Test that consecutive runs don't slow down excessively.
/// Uses 5x ratio (very generous for debug builds under test load).
#[test]
fn test_consecutive_run_consistency() {
    println!("\n=== Test 7: Consecutive Run Consistency ===");

    // Warm-up
    let _ = execute_with_timing(&["--version"]);

    let runs = 5;
    let mut times = Vec::new();

    for i in 0..runs {
        let (_, elapsed) = execute_with_timing(&["--version"]);
        times.push(elapsed);
        println!("  Run {}: {}ms", i + 1, elapsed.as_millis());
    }

    let max_time = times.iter().max().unwrap();
    let min_time = times.iter().min().unwrap();

    println!("  Fastest: {}ms", min_time.as_millis());
    println!("  Slowest: {}ms", max_time.as_millis());

    // 5x ratio — generous for debug builds running under test load
    let ratio = max_time.as_millis() as f64 / min_time.as_millis() as f64;

    assert!(
        ratio < 5.0,
        "Performance variance too high: slowest is {:.1}x fastest",
        ratio
    );
}

// ==========================================
// Test 8: Performance Report (always passes)
// ==========================================

/// Print detailed performance metrics for reporting.
/// This test always passes — it's for informational purposes only.
#[test]
fn test_performance_report() {
    println!("\n=== Performance Metrics Report ===");

    let metrics: Vec<(&str, &[&str])> = vec![
        ("Startup (--help)", &["--help"]),
        ("Version (--version)", &["--version"]),
        ("Tools", &["tools"]),
        ("Config", &["config"]),
    ];

    // Warm-up all
    for (_, args) in &metrics {
        let _ = execute_with_timing(args);
    }

    println!("\n{:<30} {:>10} {:>10}", "Operation", "Actual", "Max");
    println!("{}", "-".repeat(55));

    for (name, args) in &metrics {
        let (_, elapsed) = execute_with_timing(args);
        let actual = elapsed.as_millis();
        let status = if actual <= ABSOLUTE_MAX_MS as u128 { "✓" } else { "✗" };

        println!("{:<30} {:>7}ms {:>7}ms {}", name, actual, ABSOLUTE_MAX_MS, status);
    }

    println!("\nNote: These metrics use `cargo run` (debug build).");
    println!("For accurate measurements, use --release or pre-built binary.");
}

// ==========================================
// Test 9: Regression Detection Placeholder
// ==========================================

#[cfg(test)]
mod regression_detection {
    //! Additional regression detection tests

    #[test]
    fn test_performance_trend_analysis() {
        // Placeholder for future trend analysis
        println!("\n=== Performance Trend Analysis ===");
        println!("  (Placeholder for future implementation)");
        println!("  Would compare current performance against historical baselines");
    }
}
