//! Edge case and corner case integration tests
//!
//! Tests for unusual inputs, boundary conditions, and edge cases

use assert_cmd::Command;
use tempfile::TempDir;

/// Test that empty command-line arguments are handled gracefully
#[test]
fn test_empty_arguments() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Test with empty string argument
    cmd.arg("search").arg("");

    let output = cmd.output().expect("Failed to execute with empty argument");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should not panic
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Empty argument should not cause panic\nCombined output: {}",
        combined
    );
}

/// Test that whitespace-only arguments are handled gracefully
#[test]
fn test_whitespace_arguments() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Test with whitespace-only string
    cmd.arg("search").arg("   \t\n   ");

    let output = cmd.output().expect("Failed to execute with whitespace argument");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should not panic
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Whitespace argument should not cause panic\nCombined output: {}",
        combined
    );
}

/// Test that very long command lines are handled without crashes
#[test]
fn test_very_long_command_line() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Create a very long argument (>10KB)
    let long_arg = "x".repeat(15_000);

    cmd.arg("search").arg(&long_arg);

    let output = cmd.output().expect("Failed to execute with long argument");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should not panic or crash
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Very long argument should not cause panic\nCombined output: {}",
        combined
    );

    // Should handle gracefully (either succeed with truncated query or show error)
    assert!(
        output.status.success() || combined.to_lowercase().contains("error"),
        "Should either succeed or show error for long argument"
    );
}

/// Test that special characters in paths are handled correctly
#[test]
fn test_special_characters_in_paths() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Create file with special characters in name
    let special_names = vec![
        "test file with spaces.txt",
        "test-file_with-special@chars#.txt",
        "file_with_emoji_😀.txt",
        "file_with_quotes'\".txt",
    ];

    for name in special_names {
        let file_path = temp_dir.path().join(name);
        std::fs::write(&file_path, b"test content").expect("Failed to create test file");

        let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
        cmd.arg("read").arg(file_path.to_str().unwrap());

        let output = cmd.output().expect("Failed to execute with special path");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        // Should not panic
        let combined = format!("{}{}", stdout, stderr);
        assert!(
            !combined.contains("panicked") && !combined.contains("stack backtrace"),
            "Special characters in path '{}' should not cause panic\nCombined output: {}",
            name,
            combined
        );
    }
}

/// Test that Unicode and non-ASCII characters are handled correctly
#[test]
fn test_unicode_handling() {
    // Test with various Unicode strings
    let unicode_strings = vec![
        "こんにちは世界",  // Japanese
        "Привет мир",     // Russian
        "مرحبا بالعالم",   // Arabic (RTL)
        "🎉🚀✨",          // Emojis
        "∑∫√∞≈≠≤≥",      // Math symbols
    ];

    for unicode_str in unicode_strings {
        let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
        cmd.arg("search").arg(unicode_str);

        let output = cmd.output().expect("Failed to execute with unicode");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        // Should not panic
        let combined = format!("{}{}", stdout, stderr);
        assert!(
            !combined.contains("panicked") && !combined.contains("stack backtrace"),
            "Unicode string '{}' should not cause panic\nCombined output: {}",
            unicode_str,
            combined
        );

        // Should be valid UTF-8
        assert!(std::str::from_utf8(&output.stdout).is_ok());
        assert!(std::str::from_utf8(&output.stderr).is_ok());
    }
}

/// Test that concurrent access to config/cache doesn't cause issues
#[test]
fn test_concurrent_config_access() {
    use std::thread;

    let handles: Vec<_> = (0..5)
        .map(|_| {
            thread::spawn(|| {
                let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
                cmd.arg("config").arg("get");

                let output = cmd.output().expect("Failed to execute concurrent config");
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);

                // Should not panic
                let combined = format!("{}{}", stdout, stderr);
                assert!(
                    !combined.contains("panicked") && !combined.contains("stack backtrace"),
                    "Concurrent config access should not cause panic\nCombined output: {}",
                    combined
                );

                // No data race indicators
                assert!(
                    !combined.contains("data race")
                        && !combined.contains("corrupted")
                        && !combined.contains("memory leak"),
                    "Should not show data race indicators"
                );
            })
        })
        .collect();

    // Wait for all threads to complete
    for handle in handles {
        handle.join().expect("Thread should complete successfully");
    }
}

/// Test that invalid JSON responses are handled gracefully
#[test]
fn test_invalid_json_response_handling() {
    // This tests the client's resilience to malformed API responses
    // We use search with an invalid endpoint to trigger error handling

    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Use invalid port to trigger connection error
    cmd.arg("search")
        .arg("test")
        .arg("--endpoint")
        .arg("http://localhost:9999/nonexistent");

    let output = cmd.output().expect("Failed to execute with invalid endpoint");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should not panic
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Invalid endpoint should not cause panic\nCombined output: {}",
        combined
    );

    // Should show connection error
    assert!(
        combined.to_lowercase().contains("connection")
            || combined.to_lowercase().contains("failed")
            || combined.to_lowercase().contains("error"),
        "Should show connection error"
    );
}

/// Test that malformed config files are handled gracefully
#[test]
fn test_malformed_config_file() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let config_path = temp_dir.path().join("sovereign.toml");

    // Write invalid TOML
    std::fs::write(&config_path, "invalid toml content [[[")
        .expect("Failed to write invalid config");

    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd.env("SOV_CLI_CONFIG", config_path.to_str().unwrap());
    cmd.arg("config");

    let output = cmd.output().expect("Failed to execute with malformed config");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should not panic — CLI handles malformed config gracefully
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Malformed config should not cause panic\nCombined output: {}",
        combined
    );

    // CLI should either report the error or fall back to defaults (both are valid graceful handling)
    // The important thing is it doesn't crash
    assert!(
        output.status.success() || combined.to_lowercase().contains("error"),
        "Should either succeed with defaults or report an error gracefully\nCombined output: {}",
        combined
    );
}

/// Test that missing cache directory is handled gracefully
#[test]
fn test_missing_cache_directory() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let cache_path = temp_dir.path().join("nonexistent_cache");

    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd.env("SOV_CLI_CACHE_DIR", cache_path.to_str().unwrap());
    cmd.arg("search").arg("test");

    let output = cmd.output().expect("Failed to execute with missing cache dir");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should not panic - should create cache dir or handle gracefully
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Missing cache dir should not cause panic\nCombined output: {}",
        combined
    );
}

/// Test that corrupted cache files don't cause crashes
#[test]
fn test_corrupted_cache_file() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let cache_dir = temp_dir.path().join("cache");
    std::fs::create_dir_all(&cache_dir).expect("Failed to create cache dir");

    // Create corrupted cache file
    let cache_file = cache_dir.join("search_cache.json");
    std::fs::write(&cache_file, b"{invalid json content [[[")
        .expect("Failed to write corrupted cache");

    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd.env("SOV_CLI_CACHE_DIR", cache_dir.to_str().unwrap());
    cmd.arg("search").arg("test");

    let output = cmd.output().expect("Failed to execute with corrupted cache");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should not panic - should recreate cache or ignore
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Corrupted cache should not cause panic\nCombined output: {}",
        combined
    );
}

/// Test that null bytes in input are handled safely
#[test]
fn test_null_bytes_in_input() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("test_null.txt");

    // Write content with null bytes
    std::fs::write(&file_path, b"test\x00content\x00here")
        .expect("Failed to write file with null bytes");

    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd.arg("read").arg(file_path.to_str().unwrap());

    let output = cmd.output().expect("Failed to execute with null bytes");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should not panic
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Null bytes should not cause panic\nCombined output: {}",
        combined
    );
}

/// Test that extremely long paths are handled
#[test]
fn test_very_long_path() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Create deeply nested directory structure
    let mut long_path = temp_dir.path().to_path_buf();
    for i in 0..20 {
        long_path = long_path.join(format!("directory_with_very_long_name_{}", i));
    }
    std::fs::create_dir_all(&long_path).expect("Failed to create long path");

    let file_path = long_path.join("test.txt");
    std::fs::write(&file_path, b"test content").expect("Failed to write file");

    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd.arg("read").arg(file_path.to_str().unwrap());

    let output = cmd.output().expect("Failed to execute with long path");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should not panic
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Long path should not cause panic\nCombined output: {}",
        combined
    );
}
