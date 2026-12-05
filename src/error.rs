//! Structured error types for sov-cli
//!
//! This module defines the `SovaError` enum which provides typed errors
//! for different failure scenarios in the sov-cli application.

use thiserror::Error;

/// Main error type for sov-cli
///
/// This enum represents all possible error conditions that can occur
/// during the execution of sov-cli operations.
#[derive(Error, Debug)]
pub enum SovaError {
    /// Configuration-related errors (loading, parsing, validation)
    #[error("Config error: {0}")]
    ConfigError(String),

    /// Tool execution errors (compute, vision, search, etc.)
    #[error("Tool error in '{tool}': {message}")]
    ToolError { tool: String, message: String },

    /// Network-related errors (HTTP requests, timeouts)
    #[error("Network error: {0}")]
    NetworkError(String),

    /// Validation errors (input validation, parameter checks)
    #[error("Validation error: {0}")]
    ValidationError(String),

    /// Serialization/deserialization errors (JSON, TOML)
    #[error("Serialization error: {0}")]
    SerializationError(String),
}

// Note: From<SovaError> for anyhow::Error is automatically provided by anyhow
// since SovaError implements std::error::Error (via thiserror derive)

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn test_error_display() {
        let config_err = SovaError::ConfigError("failed to load config".to_string());
        assert!(config_err.to_string().contains("Config error"));

        let tool_err = SovaError::ToolError {
            tool: "compute".to_string(),
            message: "connection refused".to_string(),
        };
        assert!(tool_err.to_string().contains("compute"));
        assert!(tool_err.to_string().contains("connection refused"));

        let network_err = SovaError::NetworkError("timeout".to_string());
        assert!(network_err.to_string().contains("Network error"));

        let validation_err = SovaError::ValidationError("invalid port".to_string());
        assert!(validation_err.to_string().contains("Validation error"));

        let serial_err = SovaError::SerializationError("invalid JSON".to_string());
        assert!(serial_err.to_string().contains("Serialization error"));
    }

    #[test]
    fn test_error_from_config() {
        let sova_err = SovaError::ConfigError("test config error".to_string());
        let anyhow_err: anyhow::Error = sova_err.into();

        // anyhow::Error should contain the SovaError information
        assert!(anyhow_err.to_string().contains("Config error"));
    }

    #[test]
    fn test_error_chain() {
        // Test that we can create error chains through From trait
        let tool_err = SovaError::ToolError {
            tool: "vision".to_string(),
            message: "image processing failed".to_string(),
        };

        let anyhow_err: anyhow::Error = tool_err.into();
        assert!(anyhow_err.to_string().contains("vision"));
        assert!(anyhow_err.to_string().contains("image processing failed"));

        // Can also be used in Result context
        fn return_error() -> Result<(), anyhow::Error> {
            Err(SovaError::NetworkError("connection lost".to_string()).into())
        }

        let result = return_error();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("connection lost"));
    }

    #[test]
    fn test_tool_error_contains_tool_name() {
        let tool_err = SovaError::ToolError {
            tool: "compute".to_string(),
            message: "timeout".to_string(),
        };
        let error_string = tool_err.to_string();
        assert!(
            error_string.contains("compute"),
            "Error message should contain tool name 'compute'"
        );
        assert!(
            error_string.contains("timeout"),
            "Error message should contain message 'timeout'"
        );
    }

    #[test]
    fn test_network_error_message_format() {
        let network_err = SovaError::NetworkError("connection refused on port 8083".to_string());
        let error_string = network_err.to_string();
        assert!(
            error_string.contains("Network error"),
            "Error message should contain 'Network error' prefix"
        );
        assert!(
            error_string.contains("connection refused on port 8083"),
            "Error message should contain the full error details"
        );
        assert_eq!(
            error_string, "Network error: connection refused on port 8083",
            "Error message should match exact format"
        );
    }

    #[test]
    fn test_all_variants_are_send_sync() {
        // Compile-time assertion to ensure SovaError is Send + Sync
        fn _assert_send_sync<T: Send + Sync>() {}
        _assert_send_sync::<SovaError>();
    }

    #[test]
    fn test_sovaerror_display_all_variants() {
        // Test that all SovaError variants produce non-empty display strings
        let variants = vec![
            SovaError::ConfigError("config file not found".to_string()),
            SovaError::ToolError {
                tool: "compute".to_string(),
                message: "timeout".to_string(),
            },
            SovaError::NetworkError("connection refused".to_string()),
            SovaError::ValidationError("invalid parameter".to_string()),
            SovaError::SerializationError("invalid JSON syntax".to_string()),
        ];

        for variant in variants {
            let display_string = variant.to_string();
            assert!(
                !display_string.is_empty(),
                "SovaError variant should produce non-empty display string"
            );
            assert!(
                display_string.len() > 10,
                "Display string should have meaningful content (length > 10)"
            );
        }
    }

    #[test]
    fn test_sovaerror_source_chain() {
        // Create a nested error - SovaError wrapping another error
        let inner_error = std::io::Error::new(std::io::ErrorKind::NotFound, "config.toml");
        let tool_error = SovaError::ToolError {
            tool: "config".to_string(),
            message: format!("failed to load: {}", inner_error),
        };

        // Verify that source() can be accessed through the error trait
        let source = tool_error.source();
        assert!(
            source.is_none(),
            "SovaError::ToolError does not have an inner source (it stores message as String)"
        );

        // Test that when converted to anyhow::Error, the source chain is preserved
        let anyhow_error: anyhow::Error = tool_error.into();
        assert!(
            anyhow_error.to_string().contains("config"),
            "anyhow::Error should contain the tool name"
        );
    }

    #[test]
    fn test_sovaerror_from_io_error() {
        // Create a std::io::Error with ErrorKind::NotFound
        let io_error = std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "configuration file not found",
        );

        // Note: SovaError doesn't implement From<std::io::Error> directly,
        // so we test the pattern of converting IO errors to appropriate SovaError variants
        let sova_error = match io_error.kind() {
            std::io::ErrorKind::NotFound => {
                SovaError::ConfigError(format!("IO error: {}", io_error))
            }
            std::io::ErrorKind::PermissionDenied => {
                SovaError::ConfigError(format!("Permission denied: {}", io_error))
            }
            _ => SovaError::NetworkError(format!("IO error: {}", io_error)),
        };

        let error_string = sova_error.to_string();
        assert!(
            error_string.contains("not found") || error_string.contains("IO error"),
            "Display output should mention 'not found' or the original IO error message"
        );
        assert!(
            error_string.contains("Config error"),
            "Should be a ConfigError variant"
        );
    }
}
