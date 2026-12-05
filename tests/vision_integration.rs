//! Vision backend integration tests
//!
//! Tests for the three vision backends: see, ocr, and agent.
//! These tests use mock HTTP servers to simulate vision model responses,
//! ensuring deterministic and fast tests without requiring actual model servers.

use mockito::ServerGuard;
use serde_json::Value;
use std::fs;

/// Helper function to create a minimal test PNG image (1x1 red pixel)
fn create_test_image(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let test_data = vec![
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG signature
        0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, // IHDR chunk start
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, // 1x1 dimensions
        0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53, // IHDR chunk end
        0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, // IDAT chunk start
        0x54, 0x08, 0xD7, 0x63, 0xF8, 0xCF, 0xC0, 0x00, // Image data
        0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D, // IDAT chunk end
        0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, // IEND chunk
        0x44, 0xAE, 0x42, 0x60, 0x82, // IEND chunk end
    ];

    // Ensure parent directory exists
    if let Some(parent) = std::path::Path::new(path).parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, test_data)?;
    Ok(())
}

/// Helper to start mock server and return URL
async fn setup_mock_server() -> ServerGuard {
    mockito::Server::new_async().await
}

/// Helper to extract port from mock server URL
fn extract_mock_port(server: &ServerGuard) -> u16 {
    server
        .url()
        .strip_prefix("http://127.0.0.1:")
        .and_then(|s| s.split(':').next())
        .and_then(|s| s.parse::<u16>().ok())
        .expect("Failed to extract mock server port")
}

/// Test the "see" backend with a sample image
///
/// The "see" backend provides general image analysis and description.
#[tokio::test]
async fn test_see_backend_with_sample_image() {
    let mut server = setup_mock_server().await;
    let mock_port = extract_mock_port(&server);

    // Mock the /v1/models endpoint for model detection
    let models_mock = server
        .mock("GET", "/v1/models")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"data":[{"id":"Qwen3.5-2B-Q8_0.gguf"}]}"#)
        .create_async()
        .await;

    // Mock the /v1/chat/completions endpoint for vision analysis
    let completion_mock = server
        .mock("POST", "/v1/chat/completions")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            serde_json::json!({
                "choices": [{
                    "message": {
                        "content": "A small red pixel on a transparent background."
                    },
                    "index": 0
                }]
            })
            .to_string(),
        )
        .create_async()
        .await;

    // Create a temporary test image
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let image_path = temp_dir.path().join("test_see.png");
    create_test_image(image_path.to_str().expect("Invalid path"))
        .expect("Failed to create test image");

    // Create config with mock port
    let config = sov_cli::config::SovaConfig {
        vision_see_port: Some(mock_port),
        ..Default::default()
    };

    // Run the vision analysis
    let result: Result<Value, anyhow::Error> =
        sov_cli::tools::vision::run_vision(image_path.to_str().unwrap(), "Describe this image", "see", &config)
            .await;

    // Verify the result
    assert!(
        result.is_ok(),
        "Vision analysis should succeed: {:?}",
        result.err()
    );

    let response = result.unwrap();
    assert_eq!(response["status"], "success");
    assert_eq!(response["mode"], "see");
    assert_eq!(
        response["response"],
        "A small red pixel on a transparent background."
    );

    // Verify both endpoints were called
    models_mock.assert_async().await;
    completion_mock.assert_async().await;
}

/// Test the "ocr" backend with a text image
///
/// The "ocr" backend specializes in extracting text from images.
#[tokio::test]
async fn test_ocr_backend_with_text_image() {
    let mut server = setup_mock_server().await;
    let mock_port = extract_mock_port(&server);

    // Mock the /v1/models endpoint
    let models_mock = server
        .mock("GET", "/v1/models")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"data":[{"id":"Qwen3.5-2B-Q8_0.gguf"}]}"#)
        .create_async()
        .await;

    // Mock the /v1/chat/completions endpoint for OCR
    let completion_mock = server
        .mock("POST", "/v1/chat/completions")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            serde_json::json!({
                "choices": [{
                    "message": {
                        "content": "Hello World\nThis is a test image with text."
                    },
                    "index": 0
                }]
            })
            .to_string(),
        )
        .create_async()
        .await;

    // Create a temporary test image
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let image_path = temp_dir.path().join("test_ocr.png");
    create_test_image(image_path.to_str().expect("Invalid path"))
        .expect("Failed to create test image");

    // Create config with mock port
    let config = sov_cli::config::SovaConfig {
        vision_ocr_port: Some(mock_port),
        ..Default::default()
    };

    // Run the OCR analysis
    let result: Result<Value, anyhow::Error> =
        sov_cli::tools::vision::run_vision(image_path.to_str().unwrap(), "Extract all text", "ocr", &config)
            .await;

    // Verify the result
    assert!(
        result.is_ok(),
        "OCR analysis should succeed: {:?}",
        result.err()
    );

    let response = result.unwrap();
    assert_eq!(response["status"], "success");
    assert_eq!(response["mode"], "ocr");
    assert_eq!(
        response["response"],
        "Hello World\nThis is a test image with text."
    );

    // Verify both endpoints were called
    models_mock.assert_async().await;
    completion_mock.assert_async().await;
}

/// Test the "agent" backend with a complex scene
///
/// The "agent" backend provides UI automation and multimodal reasoning.
#[tokio::test]
async fn test_agent_backend_with_complex_scene() {
    let mut server = setup_mock_server().await;
    let mock_port = extract_mock_port(&server);

    // Mock the /v1/models endpoint
    let models_mock = server
        .mock("GET", "/v1/models")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"data":[{"id":"UI-TARS-2B-SFT-Q8_0.gguf"}]}"#)
        .create_async()
        .await;

    // Mock the /v1/chat/completions endpoint for agent reasoning
    let completion_mock = server
        .mock("POST", "/v1/chat/completions")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            serde_json::json!({
                "choices": [{
                    "message": {
                        "content": "This appears to be a desktop screenshot with a file explorer window open. The main subject is a folder named 'Documents' on the desktop.",
                        "reasoning_content": "I analyzed the visual elements: window title bar, folder icon, desktop background pattern, and context clues to identify this as a file manager interface."
                    },
                    "index": 0
                }]
            })
            .to_string(),
        )
        .create_async()
        .await;

    // Create a temporary test image
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let image_path = temp_dir.path().join("test_agent.png");
    create_test_image(image_path.to_str().expect("Invalid path"))
        .expect("Failed to create test image");

    // Create config with mock port
    let config = sov_cli::config::SovaConfig {
        vision_agent_port: Some(mock_port),
        ..Default::default()
    };

    // Run the agent analysis
    let result: Result<Value, anyhow::Error> = sov_cli::tools::vision::run_vision(
        image_path.to_str().unwrap(),
        "Analyze this UI and identify the main interactive element",
        "agent",
        &config,
    )
    .await;

    // Verify the result
    assert!(
        result.is_ok(),
        "Agent analysis should succeed: {:?}",
        result.err()
    );

    let response = result.unwrap();
    assert_eq!(response["status"], "success");
    assert_eq!(response["mode"], "agent");
    assert_eq!(response["model"], "UI-TARS-2B-SFT-Q8_0.gguf");
    assert!(response["has_reasoning"].as_bool().unwrap_or(false));
    assert!(
        response["reasoning"]
            .as_str()
            .unwrap_or("")
            .contains("visual elements")
    );

    // Verify both endpoints were called
    models_mock.assert_async().await;
    completion_mock.assert_async().await;
}

/// Test error handling when backend is unavailable
#[tokio::test]
async fn test_vision_backend_unavailable_error() {
    // Use port 0 which should be unavailable
    let config = sov_cli::config::SovaConfig {
        vision_see_port: Some(0),
        ..Default::default()
    };

    // Create a temporary test image
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let image_path = temp_dir.path().join("test_error.png");
    create_test_image(image_path.to_str().expect("Invalid path"))
        .expect("Failed to create test image");

    // Run the vision analysis (should fail gracefully)
    let result: Result<Value, anyhow::Error> =
        sov_cli::tools::vision::run_vision(image_path.to_str().unwrap(), "Describe this", "see", &config)
            .await;

    // Verify the result is an error
    assert!(result.is_err(), "Should return an error when backend is unavailable");

    let error_msg = result.unwrap_err().to_string().to_lowercase();
    assert!(
        error_msg.contains("http") || error_msg.contains("network") || error_msg.contains("connect") || error_msg.contains("invalid"),
        "Error message should mention connection/HTTP issue: {}",
        error_msg
    );
}

/// Test error handling for invalid image file
#[tokio::test]
async fn test_vision_invalid_image_file() {
    let config = sov_cli::config::SovaConfig::default();

    // Use a non-existent image path
    let nonexistent_path = "/tmp/nonexistent_test_vision_image_xyz123.png";

    // Run the vision analysis (should fail gracefully)
    let result: Result<Value, anyhow::Error> = sov_cli::tools::vision::run_vision(nonexistent_path, "Describe this", "see", &config)
        .await;

    // Verify the result is an error
    assert!(result.is_err(), "Should return an error for invalid file");

    let error_msg = result.unwrap_err().to_string().to_lowercase();
    assert!(
        error_msg.contains("file") || error_msg.contains("no such") || error_msg.contains("not found"),
        "Error message should mention file issue: {}",
        error_msg
    );
}

/// Test error handling for unknown vision mode
#[tokio::test]
async fn test_vision_unknown_mode() {
    let config = sov_cli::config::SovaConfig::default();

    // Create a temporary test image
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let image_path = temp_dir.path().join("test_mode.png");
    create_test_image(image_path.to_str().expect("Invalid path"))
        .expect("Failed to create test image");

    // Run the vision analysis with an invalid mode
    let result: Result<Value, anyhow::Error> = sov_cli::tools::vision::run_vision(
        image_path.to_str().unwrap(),
        "Describe this",
        "invalid_mode_xyz",
        &config,
    )
    .await;

    // Verify the result is an error
    assert!(result.is_err(), "Should return an error for unknown mode");

    let error_msg = result.unwrap_err().to_string().to_lowercase();
    assert!(
        error_msg.contains("mode") || error_msg.contains("unknown"),
        "Error message should mention mode issue: {}",
        error_msg
    );
}

/// Test that vision backends handle model detection failure gracefully
#[tokio::test]
async fn test_vision_model_detection_fallback() {
    let mut server = setup_mock_server().await;
    let mock_port = extract_mock_port(&server);

    // Mock the /v1/models endpoint to return empty list (no models available)
    let models_mock = server
        .mock("GET", "/v1/models")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"data":[]}"#)
        .create_async()
        .await;

    // Mock the /v1/chat/completions endpoint to accept the fallback model
    let completion_mock = server
        .mock("POST", "/v1/chat/completions")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            serde_json::json!({
                "choices": [{
                    "message": {
                        "content": "Fallback model response"
                    },
                    "index": 0
                }]
            })
            .to_string(),
        )
        .create_async()
        .await;

    // Create a temporary test image
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let image_path = temp_dir.path().join("test_fallback.png");
    create_test_image(image_path.to_str().expect("Invalid path"))
        .expect("Failed to create test image");

    // Create config with mock port
    let config = sov_cli::config::SovaConfig {
        vision_see_port: Some(mock_port),
        ..Default::default()
    };

    // Run the vision analysis (should use fallback model)
    let result: Result<Value, anyhow::Error> =
        sov_cli::tools::vision::run_vision(image_path.to_str().unwrap(), "Describe this", "see", &config)
            .await;

    // Verify the result succeeds with fallback
    assert!(
        result.is_ok(),
        "Vision analysis should succeed with fallback model: {:?}",
        result.err()
    );

    let response = result.unwrap();
    assert_eq!(response["status"], "success");
    assert_eq!(response["model"], "Qwen3.5-2B-Q8_0.gguf"); // Fallback model

    // Verify the models endpoint was called (even though it returned empty)
    models_mock.assert_async().await;
    completion_mock.assert_async().await;
}
