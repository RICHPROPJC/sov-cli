//! Integration tests for sov-cli
//!
//! This module contains end-to-end tests that verify the entire CLI workflow
//! from command invocation to JSON output parsing.

// Include common module
include!("../common/mod.rs");

// Test modules - integration test implementations
mod search_pipeline;
// mod vision_workflow;
// mod error_recovery;

#[cfg(test)]
mod framework_tests {
    use super::common::*;

    /// Test that the CLI can be invoked and returns JSON output
    #[test]
    fn test_cli_invokes_without_panic() {
        // This test verifies that the basic infrastructure works
        // The actual command will fail (no arguments), but we should get JSON output
        let result = run_sov_cli(&["--help"]);
        // Help command should succeed
        // We just verify the process doesn't crash
        assert!(result.exit_code == 0 || result.stdout.contains("Sovereign CLI"));
    }

    /// Test that JSON parsing works correctly
    #[test]
    fn test_json_parsing() {
        let test_json = r#"{"success": true, "data": {"test": "value"}}"#;
        let (success, data, error) = parse_cli_output(test_json);
        assert!(success);
        assert!(data.is_some());
        assert!(error.is_none());
    }

    /// Test that the framework can capture and parse CLI output
    #[test]
    fn test_framework_can_capture_output() {
        // Test with a simple command that should fail predictably
        let result = run_sov_cli(&["compute", ""]);
        // We don't care about success/failure, just that we got output
        assert!(!result.stdout.is_empty() || !result.stderr.is_empty());
    }
}
