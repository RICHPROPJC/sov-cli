//! Response schemas for CLI operations.
//!
//! This module defines the standard response wrapper types used throughout
//! sov-cli for consistent JSON output formatting.

use serde::{Deserialize, Serialize};

/// Standard response wrapper for CLI operations.
///
/// This struct provides a consistent format for all CLI responses, with separate
/// fields for successful data and error messages. The `data` and `error` fields
/// are automatically omitted from serialization when `None`.
///
/// # Type Parameters
///
/// * `T` - The type of data to return on success
///
/// # Fields
///
/// * `success` - Boolean indicating whether the operation succeeded
/// * `data` - Optional data payload on success
/// * `error` - Optional error message on failure
#[derive(Serialize, Deserialize, Debug)]
pub struct CliResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T> CliResponse<T> {
    /// Creates a successful response with data.
    ///
    /// # Arguments
    ///
    /// * `data` - The data payload to include in the response
    ///
    /// # Returns
    ///
    /// A `CliResponse` with `success: true`, the provided data, and no error
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    /// Creates an error response with a message.
    ///
    /// # Arguments
    ///
    /// * `msg` - The error message describing what went wrong
    ///
    /// # Returns
    ///
    /// A `CliResponse` with `success: false`, no data, and the provided error message
    pub fn error(msg: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn test_success_response_serializes() {
        let response = CliResponse::success(json!({"key": "value"}));
        let serialized = serde_json::to_string(&response).unwrap();
        let parsed: Value = serde_json::from_str(&serialized).unwrap();

        assert_eq!(parsed["success"], true);
        assert_eq!(parsed["data"]["key"], "value");
    }

    #[test]
    fn test_error_response_serializes() {
        let response: CliResponse<String> = CliResponse::error("test error".into());
        let serialized = serde_json::to_string(&response).unwrap();
        let parsed: Value = serde_json::from_str(&serialized).unwrap();

        assert_eq!(parsed["success"], false);
        assert_eq!(parsed["error"], "test error");
    }

    #[test]
    fn test_success_skips_null_error() {
        let response = CliResponse::success(json!({"key": "value"}));
        let serialized = serde_json::to_string(&response).unwrap();

        // Verify "error" key is NOT in the serialized JSON
        assert!(!serialized.contains("\"error\""));
    }

    #[test]
    fn test_error_skips_null_data() {
        let response: CliResponse<String> = CliResponse::error("test error".into());
        let serialized = serde_json::to_string(&response).unwrap();

        // Verify "data" key is NOT in the serialized JSON
        assert!(!serialized.contains("\"data\""));
    }

    #[test]
    fn test_success_response_with_none_data() {
        // Create a success response with None data (edge case)
        let response: CliResponse<String> = CliResponse {
            success: true,
            data: None,
            error: None,
        };
        let serialized = serde_json::to_string(&response).unwrap();
        let parsed: Value = serde_json::from_str(&serialized).unwrap();

        assert_eq!(parsed["success"], true);
        // Verify "data" key is skipped when None
        assert!(!serialized.contains("\"data\""));
        // Verify "error" key is also skipped when None
        assert!(!serialized.contains("\"error\""));
    }

    #[test]
    fn test_error_response_deserialize() {
        let json_str = r#"{"success":false,"error":"test error message"}"#;
        let parsed: CliResponse<String> = serde_json::from_str(json_str).unwrap();

        assert!(!parsed.success);
        assert_eq!(parsed.data, None);
        assert_eq!(parsed.error, Some("test error message".to_string()));
    }

    #[test]
    fn test_response_round_trip() {
        let original = CliResponse::success(json!({"key": "value", "number": 42}));
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: CliResponse<Value> = serde_json::from_str(&serialized).unwrap();

        assert_eq!(original.success, deserialized.success);
        assert_eq!(original.data, deserialized.data);
        assert_eq!(original.error, deserialized.error);
    }
}
