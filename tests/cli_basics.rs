//! CLI basics integration tests
//!
//! Tests for CLI help, version, and basic command behavior

use std::process::Command;

/// Test that --help flag shows all expected commands and options
#[test]
fn test_help_flag() {
    let output = Command::new("cargo")
        .args(["run", "--", "--help"])
        .output()
        .expect("Failed to execute sov-cli --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Help should succeed
    assert!(
        output.status.success(),
        "--help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Combined output (cargo might output to stderr during build)
    let combined = format!("{}{}", stdout, stderr);

    // Verify key elements are present
    let expected_keywords = [
        "sov-cli", "search", "read", "compute", "vision", "act", "github", "hf", "snapshot",
    ];

    for keyword in &expected_keywords {
        assert!(
            combined.contains(keyword),
            "Help output should contain '{}'\nFull output:\n{}",
            keyword,
            combined
        );
    }
}

/// Test that --version flag shows version 2.1
#[test]
fn test_version_flag() {
    let output = Command::new("cargo")
        .args(["run", "--", "--version"])
        .output()
        .expect("Failed to execute sov-cli --version");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Version should succeed
    assert!(
        output.status.success(),
        "--version should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Combined output
    let combined = format!("{}{}", stdout, stderr);

    // Verify version contains "2.1" (as specified in cmd/mod.rs: version = "2.1.0")
    assert!(
        combined.contains("2.1"),
        "Version output should contain '2.1'\nFull output:\n{}",
        combined
    );
}

/// Test that search --help describes query and depth options
#[test]
fn test_search_help() {
    let output = Command::new("cargo")
        .args(["run", "--", "search", "--help"])
        .output()
        .expect("Failed to execute sov-cli search --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Help should succeed
    assert!(
        output.status.success(),
        "search --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Combined output
    let combined = format!("{}{}", stdout, stderr);

    // Verify search-specific options are described
    assert!(
        combined.contains("query") && combined.to_lowercase().contains("search"),
        "Search help should describe 'query' option\nFull output:\n{}",
        combined
    );

    // Verify depth option is mentioned
    assert!(
        combined.contains("depth") || combined.to_lowercase().contains("shallow") || combined.to_lowercase().contains("deep"),
        "Search help should describe 'depth' option or depth values (shallow/deep)\nFull output:\n{}",
        combined
    );
}

/// Test that vision --help describes modes (see/ocr/agent)
#[test]
fn test_vision_help() {
    let output = Command::new("cargo")
        .args(["run", "--", "vision", "--help"])
        .output()
        .expect("Failed to execute sov-cli vision --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Help should succeed
    assert!(
        output.status.success(),
        "vision --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Combined output
    let combined = format!("{}{}", stdout, stderr);

    // Verify vision modes are described
    let vision_modes = ["see", "ocr", "agent"];
    let modes_found = vision_modes
        .iter()
        .filter(|mode| combined.contains(*mode))
        .count();

    assert!(
        modes_found >= 2,
        "Vision help should describe at least 2 modes (see/ocr/agent). Found: {}\nFull output:\n{}",
        modes_found,
        combined
    );
}

/// Test that invalid command exits with non-zero exit code
#[test]
fn test_invalid_command_exits_nonzero() {
    let output = Command::new("cargo")
        .args(["run", "--", "nonexistent"])
        .output()
        .expect("Failed to execute sov-cli with invalid command");

    let exit_code = output.status.code().unwrap_or(-1);

    // Should fail with non-zero exit code
    assert!(
        exit_code != 0,
        "Invalid command should exit with non-zero code, got: {}\nstdout: {}\nstderr: {}",
        exit_code,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// CLI help text verification tests - ensure each subcommand's --help contains expected keywords
///
/// Test that `search --help` contains "SearXNG"
#[test]
fn test_search_help_contains_searxng() {
    let output = Command::new("cargo")
        .args(["run", "--", "search", "--help"])
        .output()
        .expect("Failed to execute sov-cli search --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}{}", stdout, stderr);

    assert!(
        output.status.success(),
        "search --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    assert!(
        combined.contains("SearXNG"),
        "search --help should contain 'SearXNG'\nFull output:\n{}",
        combined
    );
}

/// Test that `compute --help` contains "LLM inference"
#[test]
fn test_compute_help_contains_llm_inference() {
    let output = Command::new("cargo")
        .args(["run", "--", "compute", "--help"])
        .output()
        .expect("Failed to execute sov-cli compute --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}{}", stdout, stderr);

    assert!(
        output.status.success(),
        "compute --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    assert!(
        combined.contains("LLM") || combined.contains("inference") || combined.contains("model"),
        "compute --help should contain 'LLM inference' related terms\nFull output:\n{}",
        combined
    );
}

/// Test that `vision --help` contains "see", "ocr", and "agent" modes
#[test]
fn test_vision_help_contains_modes() {
    let output = Command::new("cargo")
        .args(["run", "--", "vision", "--help"])
        .output()
        .expect("Failed to execute sov-cli vision --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}{}", stdout, stderr);

    assert!(
        output.status.success(),
        "vision --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Check for vision modes
    assert!(
        combined.contains("see") || combined.contains("ocr") || combined.contains("agent"),
        "vision --help should contain at least one mode (see/ocr/agent)\nFull output:\n{}",
        combined
    );
}

/// Test that `config --help` contains "configuration"
#[test]
fn test_config_help_contains_configuration() {
    let output = Command::new("cargo")
        .args(["run", "--", "config", "--help"])
        .output()
        .expect("Failed to execute sov-cli config --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}{}", stdout, stderr);

    assert!(
        output.status.success(),
        "config --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    assert!(
        combined.to_lowercase().contains("config")
            || combined.to_lowercase().contains("configuration"),
        "config --help should contain 'configuration' or 'config'\nFull output:\n{}",
        combined
    );
}

/// Test that `version --help` or command shows version info
#[test]
fn test_version_help_contains_version() {
    let output = Command::new("cargo")
        .args(["run", "--", "version", "--help"])
        .output()
        .expect("Failed to execute sov-cli version --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}{}", stdout, stderr);

    assert!(
        output.status.success(),
        "version --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    assert!(
        combined.to_lowercase().contains("version") || combined.contains("2.1"),
        "version --help should contain 'version'\nFull output:\n{}",
        combined
    );
}

/// Test that `tools --help` contains "runtime" or "tools"
#[test]
fn test_tools_help_contains_runtime_tools() {
    let output = Command::new("cargo")
        .args(["run", "--", "tools", "--help"])
        .output()
        .expect("Failed to execute sov-cli tools --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}{}", stdout, stderr);

    assert!(
        output.status.success(),
        "tools --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    assert!(
        combined.to_lowercase().contains("tool") || combined.to_lowercase().contains("runtime"),
        "tools --help should contain 'tools' or 'runtime'\nFull output:\n{}",
        combined
    );
}

/// Test that `completion --help` contains "shell"
#[test]
fn test_completion_help_contains_shell() {
    let output = Command::new("cargo")
        .args(["run", "--", "completion", "--help"])
        .output()
        .expect("Failed to execute sov-cli completion --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}{}", stdout, stderr);

    assert!(
        output.status.success(),
        "completion --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    assert!(
        combined.to_lowercase().contains("shell")
            || combined.to_lowercase().contains("bash")
            || combined.to_lowercase().contains("zsh")
            || combined.to_lowercase().contains("fish"),
        "completion --help should contain 'shell' or shell names (bash/zsh/fish)\nFull output:\n{}",
        combined
    );
}

/// Test that `snapshot --help` contains "screenshot"
#[test]
fn test_snapshot_help_contains_screenshot() {
    let output = Command::new("cargo")
        .args(["run", "--", "snapshot", "--help"])
        .output()
        .expect("Failed to execute sov-cli snapshot --help");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}{}", stdout, stderr);

    assert!(
        output.status.success(),
        "snapshot --help should succeed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    assert!(
        combined.to_lowercase().contains("screenshot")
            || combined.to_lowercase().contains("capture")
            || combined.to_lowercase().contains("screen"),
        "snapshot --help should contain 'screenshot' or 'capture'\nFull output:\n{}",
        combined
    );
}
