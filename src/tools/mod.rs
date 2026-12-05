//! Tool implementations for sov-cli.
//!
//! This module provides various tools including web search, GitHub operations,
//! system interactions, and more.

pub mod compute;
pub mod github;
pub mod huggingface;
pub mod local;
pub mod search;
pub mod shell;
pub mod sys;
pub mod unified_search;
pub mod vision;
pub mod web;
pub mod memory;

/// Performs a web search using the configured SearXNG instance.
///
/// # Arguments
///
/// * `query` - The search query string
/// * `limit` - Maximum number of results to return
/// * `search_url` - URL of the SearXNG instance
///
/// # Returns
///
/// A JSON value containing the search results
///
/// # Errors
///
/// Returns an error if the search request fails or the response is invalid
pub async fn run_web_search(
    query: &str,
    limit: usize,
    search_url: &str,
) -> Result<serde_json::Value, anyhow::Error> {
    let results = search::query_searxng(query, limit, search_url).await?;
    Ok(serde_json::json!(results))
}

/// Fetches and extracts rendered text content from multiple URLs in batch.
///
/// # Arguments
///
/// * `urls` - Vector of URLs to fetch and extract text from
///
/// # Returns
///
/// A JSON value containing the extracted text content for each URL
///
/// # Errors
///
/// Returns an error if any HTTP request fails or response parsing fails
pub async fn run_web_extract_batch(urls: Vec<String>) -> Result<serde_json::Value, anyhow::Error> {
    let result = web::fetch_rendered_text_batch(urls).await?;
    let parsed: serde_json::Value = serde_json::from_str(&result)?;
    Ok(parsed)
}

/// Clones a GitHub repository and maps its structure to a JSON representation.
///
/// # Arguments
///
/// * `url` - GitHub repository URL (e.g., <https://github.com/user/repo>)
///
/// # Returns
///
/// A JSON value containing the repository's file tree and metadata
///
/// # Errors
///
/// Returns an error if the URL is invalid, clone fails, or repo mapping fails
///
/// # Notes
///
/// This function runs in a blocking task to avoid blocking the async runtime
pub async fn run_github_fetch(url: &str) -> Result<serde_json::Value, anyhow::Error> {
    let url = url.to_string();
    let result = tokio::task::spawn_blocking(move || github::clone_and_map_repo(&url)).await??;
    Ok(serde_json::json!(result))
}

/// Captures a snapshot of the current system state.
///
/// # Returns
///
/// A JSON value containing system information including OS details, memory usage,
/// and other relevant system metrics
///
/// # Errors
///
/// Returns an error if system information gathering fails
pub async fn run_sys_snapshot(output_file: Option<&str>) -> Result<serde_json::Value, anyhow::Error> {
    let result = sys::run_sys_snapshot(output_file).await?;
    Ok(serde_json::json!(result))
}

/// Performs a system action such as mouse click, key press, or text input.
///
/// # Arguments
///
/// * `action` - The type of action to perform (e.g., "click", "type", "keypress")
/// * `x` - Optional X coordinate for click actions
/// * `y` - Optional Y coordinate for click actions
/// * `text` - Optional text content for type actions
///
/// # Returns
///
/// A JSON value containing the action result status
///
/// # Errors
///
/// Returns an error if the action fails or parameters are invalid
pub async fn run_sys_act(
    action: &str,
    x: Option<i32>,
    y: Option<i32>,
    text: Option<&str>,
) -> Result<serde_json::Value, anyhow::Error> {
    let result = sys::run_sys_act(action, x, y, text).await?;
    Ok(serde_json::json!(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_run_web_extract_batch_empty_input() {
        // Test that empty input is handled gracefully without panic
        let result = run_web_extract_batch(vec![]).await;

        // Should return Ok (empty array) or Err, but not panic
        match result {
            Ok(val) => {
                // If successful, should be valid JSON (empty array or similar)
                assert!(val.is_array() || val.is_object());
            }
            Err(_) => {
                // Error is also acceptable - the important thing is no panic
            }
        }
    }

    #[tokio::test]
    async fn test_run_github_fetch_invalid_url() {
        // Test that invalid URL returns error (not panic)
        let result = run_github_fetch("not-a-url").await;

        // Should return Err for invalid URL
        assert!(
            result.is_err(),
            "Expected error for invalid URL, got: {:?}",
            result
        );
    }

    #[tokio::test]
    async fn test_run_sys_act_returns_json() {
        // Test that sys_act always returns valid JSON object
        let result = run_sys_act("click", Some(0), Some(0), None).await;

        // Should succeed and return valid JSON
        assert!(result.is_ok(), "Expected Ok result, got: {:?}", result);

        let json_val = result.unwrap();
        // Should be a JSON object (not array, string, etc.)
        assert!(
            json_val.is_object(),
            "Expected JSON object, got: {}",
            json_val
        );

        // Should have at least a "status" field
        assert!(
            json_val.get("status").is_some(),
            "Expected 'status' field in result"
        );
    }

    /// S150 Test 1: Mock compute tool dispatch and verify JSON response structure
    #[tokio::test]
    async fn test_run_compute_with_mock_response() {
        // Test that compute tool returns structured JSON response even when server unavailable
        // (compute.run_compute returns Ok with error status instead of Err for network issues)
        let config = crate::config::SovaConfig::default();
        let result = compute::run_compute("test prompt", 9999, &config).await;

        // Should return Ok (compute wraps errors in JSON response)
        assert!(result.is_ok(), "Expected Ok result from compute");

        let json_val = result.unwrap();
        // Should be a JSON object
        assert!(
            json_val.is_object(),
            "Expected JSON object, got: {}",
            json_val
        );

        // Should have at least a "status" field
        assert!(
            json_val.get("status").is_some(),
            "Expected 'status' field in result"
        );

        // When server unavailable, status should be "error"
        let status = json_val["status"].as_str();
        assert_eq!(status, Some("error"), "Expected error status when server unavailable");

        // Should include error information
        assert!(
            json_val.get("error").is_some(),
            "Expected 'error' field when status is error"
        );
    }

    /// S150 Test 2: Test vision tool with non-existent image path
    #[tokio::test]
    async fn test_run_vision_invalid_image_path() {
        // Use a path that definitely doesn't exist
        let config = crate::config::SovaConfig::default();
        let nonexistent_path = "/tmp/this_image_definitely_does_not_exist_12345.png";

        let result = vision::run_vision(nonexistent_path, "test", "see", &config).await;

        // Should return Err for non-existent file
        assert!(result.is_err(), "Expected error for non-existent image path");

        // Verify the error mentions file-related issues
        let err = result.unwrap_err();
        let err_msg = err.to_string().to_lowercase();
        assert!(
            err_msg.contains("no such file") || err_msg.contains("not found") || err_msg.contains("cannot find"),
            "Expected file not found error, got: {}",
            err
        );
    }

    /// S150 Test 3: Dispatch with unknown tool name returns appropriate error
    #[tokio::test]
    async fn test_tool_dispatch_unknown_tool() {
        // Test vision with unknown mode (which acts like unknown tool dispatch)
        let config = crate::config::SovaConfig::default();
        let result = vision::run_vision("/tmp/dummy.png", "test", "unknown_mode_xyz", &config).await;

        // Should return Err for unknown mode
        assert!(result.is_err(), "Expected error for unknown vision mode");

        // Verify error message mentions the unknown mode
        let err = result.unwrap_err();
        let err_msg = err.to_string().to_lowercase();
        assert!(
            err_msg.contains("unknown") || err_msg.contains("mode"),
            "Expected error mentioning unknown mode, got: {}",
            err
        );
    }

    /// S150 Test 4: Tool dispatch with empty parameters
    #[tokio::test]
    async fn test_tool_dispatch_empty_params() {
        // Test web search with empty query (empty parameter)
        let result = run_web_search("", 10, "http://localhost:8888").await;

        // Should return Err for empty query (validation error)
        assert!(result.is_err(), "Expected error for empty search query");

        // Verify we get a proper error, not a panic
        let err = result.unwrap_err();
        // Error should be descriptive
        assert!(!err.to_string().is_empty(), "Error should have a message");
    }
}
