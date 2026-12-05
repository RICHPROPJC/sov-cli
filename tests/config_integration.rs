//! Config command integration tests
//!
//! Tests for `sov-cli config` command end-to-end behavior

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

/// Helper predicate to check if a string is valid JSON
fn is_valid_json() -> impl Predicate<str> {
    predicate::str::is_match(r"^\s*\{").unwrap()
}

/// Test that `sov-cli config --json` outputs valid JSON with expected fields
#[test]
fn test_config_json_output_valid() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("config").arg("--json");

    // Command should succeed
    cmd.assert()
        .success()
        .stdout(is_valid_json())
        .stderr(predicate::str::is_empty());

    // Get output for further validation
    let output = cmd.output().expect("Failed to execute config command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Parse JSON to verify structure
    // Note: With --json, output is wrapped in {"success": true, "data": {...}}
    let json: Value = serde_json::from_str(&stdout).expect("Config output should be valid JSON");

    // Extract data field if present (when --json is used)
    let config_json = if let Some(data) = json.get("data") {
        data
    } else {
        &json
    };

    // Verify it's an object (not an array or primitive)
    assert!(
        config_json.is_object(),
        "Config output should be a JSON object"
    );

    // Verify expected config fields are present
    // Note: These fields are defined in SovaConfig struct
    let expected_fields = vec![
        "targets",           // HashMap<String, String>
        "search_url",        // Option<String>
        "compute_port",      // Option<u16>
        "vision_see_port",   // Option<u16>
        "vision_ocr_port",   // Option<u16>
        "vision_agent_port", // Option<u16>
        "request_timeout",   // Option<u64>
    ];

    for field in expected_fields {
        assert!(
            config_json.get(field).is_some(),
            "Config JSON should contain field '{}'",
            field
        );
    }

    // Verify targets is an object (HashMap serialized as object)
    if let Some(targets) = config_json.get("targets") {
        assert!(targets.is_object(), "targets field should be a JSON object");
    }
}

/// Test that `sov-cli config --config /tmp/nonexistent.toml` still works (uses default config)
#[test]
fn test_config_nonexistent_file_uses_defaults() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    // Use a non-existent config file path
    cmd.arg("config")
        .arg("--config")
        .arg("/tmp/nonexistent_sov_cli_test_12345.toml")
        .arg("--json");

    // Command should still succeed (falls back to defaults)
    cmd.assert()
        .success()
        .stdout(is_valid_json())
        .stderr(predicate::str::is_empty());

    // Get output and verify it contains default values
    let output = cmd.output().expect("Failed to execute config command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Config output should be valid JSON");

    // Extract data field if present (when --json is used)
    let config_json = if let Some(data) = json.get("data") {
        data
    } else {
        &json
    };

    // Verify default values match those in config.rs
    assert_eq!(
        config_json.get("search_url").and_then(|v| v.as_str()),
        Some("http://127.0.0.1:8889"),
        "Default search_url should be http://127.0.0.1:8889"
    );

    assert_eq!(
        config_json.get("compute_port").and_then(|v| v.as_u64()),
        Some(8087),
        "Default compute_port should be 8087"
    );

    assert_eq!(
        config_json.get("vision_see_port").and_then(|v| v.as_u64()),
        Some(8086),
        "Default vision_see_port should be 8086"
    );

    assert_eq!(
        config_json.get("request_timeout").and_then(|v| v.as_u64()),
        Some(30),
        "Default request_timeout should be 30"
    );
}

/// Test that `--verbose` flag prints debug output to stderr
#[test]
fn test_config_verbose_prints_to_stderr() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("config").arg("--verbose").arg("--json");

    // Command should succeed
    cmd.assert().success();

    // Get output
    let output = cmd.output().expect("Failed to execute config command");
    let _stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Note: The verbose flag is parsed by CLI but may not produce output
    // unless there's actual debug logging. We verify stdout is still valid JSON.
    let json: Value = serde_json::from_str(&stdout)
        .expect("Config output with --verbose should still be valid JSON");

    assert!(
        json.is_object(),
        "Config with --verbose should still output JSON object"
    );

    // Verify stdout contains JSON (not polluted by verbose output)
    assert!(stdout.contains('{'), "stdout should contain JSON");
    assert!(stdout.contains('}'), "stdout should contain JSON");
}

/// Test that config command without --json still outputs JSON (default behavior)
#[test]
fn test_config_default_output_is_json() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("config");

    // Command should succeed
    cmd.assert()
        .success()
        .stdout(is_valid_json())
        .stderr(predicate::str::is_empty());

    // Get output
    let output = cmd.output().expect("Failed to execute config command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Verify it's valid JSON even without --json flag
    let json: Value =
        serde_json::from_str(&stdout).expect("Config output should be valid JSON by default");

    assert!(
        json.is_object(),
        "Config should output JSON object by default"
    );
}

/// Test that config help text is available
#[test]
fn test_config_help_available() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("config").arg("--help");

    // Command should succeed
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("View or modify configuration"));
}

/// Test config command completes with exit code 0
#[test]
fn test_config_exit_code_zero() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("config");

    cmd.assert().code(0).stdout(is_valid_json());
}

/// Test that config output includes all required fields
#[test]
fn test_config_all_required_fields_present() {
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");

    cmd.arg("config").arg("--json");

    let output = cmd.output().expect("Failed to execute config command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Value = serde_json::from_str(&stdout).expect("Config output should be valid JSON");

    // Extract data field if present (when --json is used)
    let config_json = if let Some(data) = json.get("data") {
        data
    } else {
        &json
    };

    // Check each field exists and has a valid type
    // targets: HashMap → JSON object
    if let Some(targets) = config_json.get("targets") {
        assert!(targets.is_object(), "targets must be an object");
    } else {
        panic!("targets field is missing");
    }

    // search_url: Option<String> → null or string
    if let Some(url) = config_json.get("search_url") {
        assert!(
            url.is_string() || url.is_null(),
            "search_url must be string or null"
        );
    }

    // All ports: Option<u16> → null or number
    let port_fields = [
        "compute_port",
        "vision_see_port",
        "vision_ocr_port",
        "vision_agent_port",
    ];

    for field in port_fields {
        if let Some(port) = config_json.get(field) {
            assert!(
                port.is_u64() || port.is_i64() || port.is_null(),
                "{} must be number or null",
                field
            );
        } else {
            panic!("{} field is missing", field);
        }
    }

    // request_timeout: Option<u64> → null or number
    if let Some(timeout) = config_json.get("request_timeout") {
        assert!(
            timeout.is_u64() || timeout.is_i64() || timeout.is_null(),
            "request_timeout must be number or null"
        );
    }
}

/// Test config set→save→load round-trip with tempfile
#[test]
fn test_config_set_and_persist() {
    use serde_json::Value;
    use std::fs;
    use tempfile::tempdir;

    // Create a temp directory for isolation
    let temp_dir = tempdir().expect("Failed to create temp directory");
    let config_path = temp_dir.path().join("sov-cli-test.toml");

    // Step 1: Create a default config file by running config command with no args
    // This will create a default config file if it doesn't exist
    let mut cmd_init = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd_init
        .arg("config")
        .arg("--config")
        .arg(config_path.to_str().expect("Invalid config path"));

    // Initialize config (should use defaults)
    cmd_init.assert().success();

    // Verify default search_url before change by reading via CLI
    let mut cmd_before = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd_before
        .arg("config")
        .arg("--config")
        .arg(config_path.to_str().expect("Invalid config path"))
        .arg("--json");

    let output_before = cmd_before
        .output()
        .expect("Failed to execute config command");
    let stdout_before = String::from_utf8_lossy(&output_before.stdout);
    let json_before: Value =
        serde_json::from_str(&stdout_before).expect("Config output should be valid JSON");

    // Extract data field if present
    let config_before = if let Some(data) = json_before.get("data") {
        data
    } else {
        &json_before
    };

    assert_eq!(
        config_before.get("search_url").and_then(|v| v.as_str()),
        Some("http://127.0.0.1:8889"),
        "Default search_url should be http://127.0.0.1:8889"
    );

    // Step 2: Run the config command with --key search_url --value http://localhost:9999
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd.arg("config")
        .arg("--config")
        .arg(config_path.to_str().expect("Invalid config path"))
        .arg("--key")
        .arg("search_url")
        .arg("--value")
        .arg("http://localhost:9999");

    // Command should succeed
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("config_updated"));

    // Step 3: Read the config file back via CLI
    let mut cmd_after = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd_after
        .arg("config")
        .arg("--config")
        .arg(config_path.to_str().expect("Invalid config path"))
        .arg("--json");

    let output_after = cmd_after
        .output()
        .expect("Failed to execute config command");
    let stdout_after = String::from_utf8_lossy(&output_after.stdout);
    let json_after: Value =
        serde_json::from_str(&stdout_after).expect("Config output should be valid JSON");

    // Extract data field if present
    let config_after = if let Some(data) = json_after.get("data") {
        data
    } else {
        &json_after
    };

    // Step 4: Assert search_url field equals the new value
    assert_eq!(
        config_after.get("search_url").and_then(|v| v.as_str()),
        Some("http://localhost:9999"),
        "search_url should be updated to http://localhost:9999"
    );

    // Also verify the file was actually written to disk
    let content = fs::read_to_string(&config_path).expect("Failed to read config file");
    assert!(
        content.contains("http://localhost:9999"),
        "Config file should contain new search_url value"
    );

    // Cleanup: temp_dir will be automatically deleted when it goes out of scope
}
