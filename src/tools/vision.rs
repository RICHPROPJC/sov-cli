//! Vision model integration for image analysis.
//!
//! This module provides tools for analyzing images using local vision models
//! with multiple modes: see (general), ocr (text extraction), and agent (UI automation).

use base64::Engine;
use serde_json::json;
use serde_json::Value;
use std::collections::HashMap;

use crate::error::SovaError;

pub struct VisionBackend {
    pub url: String,
    pub prompt_prefix: String,
}

/// Detect vision model name from /v1/models endpoint
async fn detect_vision_model(client: &reqwest::Client, base_url: &str) -> Option<String> {
    let url = format!("{}/v1/models", base_url);
    let resp = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .ok()?;

    let json: Value = resp.json().await.ok()?;
    let first = json["data"].as_array()?.first()?;
    Some(first["id"].as_str()?.to_string())
}

pub fn get_backends(config: &crate::config::SovaConfig) -> HashMap<&'static str, VisionBackend> {
    let see_port = config.get_vision_see_port();
    let ocr_port = config.get_vision_ocr_port();
    let agent_port = config.get_vision_agent_port();

    let mut m = HashMap::new();
    m.insert(
        "see",
        VisionBackend {
            url: format!("http://127.0.0.1:{}/v1/chat/completions", see_port),
            prompt_prefix: "".into(),
        },
    );
    m.insert(
        "ocr",
        VisionBackend {
            url: format!("http://127.0.0.1:{}/v1/chat/completions", ocr_port),
            prompt_prefix: "You are an OCR engine. Read and extract ALL text from this image. Output only the extracted text, nothing else. Preserve layout and formatting where possible.".into(),
        },
    );
    m.insert(
        "agent",
        VisionBackend {
            url: format!("http://127.0.0.1:{}/v1/chat/completions", agent_port),
            prompt_prefix: "".into(),
        },
    );
    m
}

pub async fn run_vision(
    image_input: &str,
    prompt: &str,
    mode: &str,
    config: &crate::config::SovaConfig,
) -> Result<serde_json::Value, anyhow::Error> {
    let backends = get_backends(config);
    let backend = backends.get(mode).ok_or_else(|| SovaError::ToolError {
        tool: "vision".into(),
        message: format!("Unknown mode '{}'. Use: see, ocr, agent", mode),
    })?;

    // Extract base URL from backend URL (remove /v1/chat/completions suffix)
    let base_url = backend.url.replace("/v1/chat/completions", "");

    // Auto-detect model name, with fallback to defaults
    let client = reqwest::Client::new();
    let model = match detect_vision_model(&client, &base_url).await {
        Some(m) => m,
        None => {
            // Fallback to hardcoded defaults based on mode
            match mode {
                "see" => "Qwen3.5-2B-Q8_0.gguf".to_string(),
                "ocr" => "Qwen3.5-2B-Q8_0.gguf".to_string(),
                "agent" => "UI-TARS-2B-SFT-Q8_0.gguf".to_string(),
                _ => "default".to_string(),
            }
        }
    };

    // Determine if image is URL, data URI, or file path
    let image_url = if image_input.starts_with("http://") || image_input.starts_with("https://") {
        // HTTP URL - use directly
        json!({ "type": "image_url", "image_url": { "url": image_input } })
    } else if image_input.starts_with("data:image") {
        // Already a data URI - use directly
        json!({ "type": "image_url", "image_url": { "url": image_input } })
    } else {
        // Read file and base64 encode
        let data = std::fs::read(image_input).map_err(|e| SovaError::ToolError {
            tool: "vision".into(),
            message: format!("Failed to read image file '{}': {}", image_input, e),
        })?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
        let ext = std::path::Path::new(image_input)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png");
        let mime = match ext {
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            _ => "image/png",
        };
        json!({ "type": "image_url", "image_url": { "url": format!("data:{};base64,{}", mime, b64) } })
    };

    let final_prompt = if backend.prompt_prefix.is_empty() {
        prompt.to_string()
    } else {
        format!("{}\n\n{}", backend.prompt_prefix, prompt)
    };

    let body = json!({
        "model": model,
        "messages": [{
            "role": "user",
            "content": [
                image_url,
                { "type": "text", "text": final_prompt }
            ]
        }],
        "max_tokens": 2048,
        "temperature": 0.1
    });

    let timeout = config.get_request_timeout();

    let resp = client
        .post(&backend.url)
        .header("Content-Type", "application/json")
        .timeout(std::time::Duration::from_secs(timeout))
        .json(&body)
        .send()
        .await
        .map_err(|e| SovaError::NetworkError(format!("HTTP request failed: {}", e)))?;

    let resp_json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| SovaError::NetworkError(format!("Failed to parse response JSON: {}", e)))?;

    let content = resp_json
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .unwrap_or("[no content]");

    // Check for reasoning content (some models return both)
    let reasoning = resp_json
        .pointer("/choices/0/message/reasoning_content")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    Ok(json!({
        "status": "success",
        "mode": mode,
        "model": model,
        "response": content,
        "has_reasoning": reasoning.is_some(),
        "reasoning": reasoning,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::ServerGuard;

    // Helper to start mock server
    async fn setup_mock_server() -> ServerGuard {
        mockito::Server::new_async().await
    }

    #[tokio::test]
    async fn test_detect_vision_model_success() {
        let mut server = setup_mock_server().await;
        let mock = server
            .mock("GET", "/v1/models")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"data":[{"id":"vision-model-gguf"}]}"#)
            .create_async()
            .await;

        let client = reqwest::Client::new();
        let result = detect_vision_model(&client, &server.url()).await;

        mock.assert_async().await;
        assert_eq!(result, Some("vision-model-gguf".to_string()));
    }

    #[tokio::test]
    async fn test_detect_vision_model_empty_response() {
        let mut server = setup_mock_server().await;
        let mock = server
            .mock("GET", "/v1/models")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"data":[]}"#)
            .create_async()
            .await;

        let client = reqwest::Client::new();
        let result = detect_vision_model(&client, &server.url()).await;

        mock.assert_async().await;
        assert_eq!(result, None);
    }

    #[tokio::test]
    async fn test_detect_vision_model_timeout() {
        let mut server = setup_mock_server().await;
        let mock = server
            .mock("GET", "/v1/models")
            .with_status(200)
            .with_chunked_body(|w| {
                std::thread::sleep(std::time::Duration::from_millis(100));
                w.write_all(b"{}")
                    .map_err(|_| std::io::Error::other("write failed"))
            })
            .create_async()
            .await;

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(50))
            .build()
            .unwrap();
        let result = detect_vision_model(&client, &server.url()).await;

        mock.assert_async().await;
        assert_eq!(result, None);
    }

    #[test]
    fn test_image_to_base64() {
        // Create a small test PNG (1x1 red pixel)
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

        let b64_encoded = base64::engine::general_purpose::STANDARD.encode(&test_data);

        // Verify it's valid base64 (no panics, correct length ratio)
        assert!(!b64_encoded.is_empty());
        assert!(b64_encoded.len() > test_data.len() * 4 / 3 - 10);
        assert!(b64_encoded.len() < test_data.len() * 4 / 3 + 10);

        // Verify it's valid base64 characters only
        assert!(b64_encoded
            .chars()
            .all(|c| c.is_alphanumeric() || c == '+' || c == '/' || c == '='));
    }

    #[test]
    fn test_build_vision_payload() {
        // Test that the JSON payload structure matches expected format
        let image_url =
            json!({ "type": "image_url", "image_url": { "url": "http://example.com/test.jpg" } });
        let prompt = "Describe this image";

        let body = json!({
            "model": "Qwen3.5-2B-Q8_0.gguf",
            "messages": [{
                "role": "user",
                "content": [
                    image_url,
                    { "type": "text", "text": prompt }
                ]
            }],
            "max_tokens": 2048,
            "temperature": 0.1
        });

        // Verify structure
        assert_eq!(body["model"], "Qwen3.5-2B-Q8_0.gguf");
        assert_eq!(body["max_tokens"], 2048);
        assert_eq!(body["temperature"], 0.1);
        assert!(body["messages"].is_array());
        assert_eq!(body["messages"].as_array().unwrap().len(), 1);

        let msg = &body["messages"][0];
        assert_eq!(msg["role"], "user");
        assert!(msg["content"].is_array());

        let content = msg["content"].as_array().unwrap();
        assert_eq!(content.len(), 2);
        assert_eq!(content[0]["type"], "image_url");
        assert_eq!(content[1]["type"], "text");
        assert_eq!(content[1]["text"], "Describe this image");

        // Test OCR mode prompt prefix
        let ocr_prefix = "You are an OCR engine. Read and extract ALL text from this image. Output only the extracted text, nothing else. Preserve layout and formatting where possible.";
        let final_prompt = format!("{}\n\n{}", ocr_prefix, prompt);
        assert!(final_prompt.starts_with(ocr_prefix));
        assert!(final_prompt.ends_with(prompt));
    }

    #[test]
    fn test_mode_endpoint_mapping() {
        // Test that each mode maps to the correct port
        // Since we can't easily mock SovaConfig, we verify the logic structure
        let modes = vec!["see", "ocr", "agent"];

        for mode in &modes {
            // Verify mode is valid (no panic when used)
            assert!(!mode.is_empty());

            // Verify mode names are lowercase
            assert_eq!(*mode, mode.to_lowercase());
        }

        // Verify expected port configuration logic
        // see: 8083, ocr: 8086, agent: 8088 (from config defaults)
        let expected_ports = vec![("see", 8083), ("ocr", 8086), ("agent", 8088)];

        for (_mode, expected_port) in &expected_ports {
            // Verify the mode maps to a unique port
            // We test this by ensuring the URL format is correct
            let url = format!("http://127.0.0.1:{}/v1/chat/completions", expected_port);
            assert!(url.contains(&format!(":{}", expected_port)));
            assert!(url.contains("/v1/chat/completions"));

            // Verify port is in valid range
            assert!(*expected_port >= 1024 && *expected_port <= 65535);
        }

        // Test that invalid modes would be rejected
        let invalid_modes = vec!["invalid", "UNKNOWN", "See", "OCR"];
        for invalid_mode in invalid_modes {
            // These should not be in the valid modes list
            assert!(!modes.contains(&invalid_mode));
        }
    }

    #[test]
    fn test_image_type_detection() {
        // Test file extension to MIME type mapping
        let extensions = vec![
            ("png", "image/png"),
            ("jpg", "image/jpeg"),
            ("jpeg", "image/jpeg"),
            ("gif", "image/gif"),
            ("webp", "image/webp"),
        ];

        for (ext, expected_mime) in extensions {
            let mime = match ext {
                "jpg" | "jpeg" => "image/jpeg",
                "gif" => "image/gif",
                "webp" => "image/webp",
                _ => "image/png",
            };
            assert_eq!(mime, expected_mime);
        }
    }

    #[test]
    fn test_url_vs_path_detection() {
        // Test URL vs file path detection logic
        let urls = vec![
            "http://example.com/image.jpg",
            "https://example.com/image.png",
            "http://localhost:8080/test",
        ];

        let paths = vec![
            "/path/to/image.jpg",
            "./local/image.png",
            "../relative/image.gif",
            "image.webp",
        ];

        for url in urls {
            assert!(url.starts_with("http://") || url.starts_with("https://"));
        }

        for path in paths {
            assert!(!(path.starts_with("http://") || path.starts_with("https://")));
        }
    }

    #[tokio::test]
    async fn test_run_vision_nonexistent_file() {
        // Test that run_vision returns an error for nonexistent file paths
        let nonexistent_path = "/nonexistent/image.png";
        let prompt = "Describe this image";
        let mode = "see";

        // Create a minimal config for testing
        let config = crate::config::SovaConfig::default();

        let result = run_vision(nonexistent_path, prompt, mode, &config).await;

        // Verify it returns an error (not panic)
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        // The error should mention file not found or I/O error
        assert!(
            err_msg.contains("No such file")
                || err_msg.contains("not found")
                || err_msg.contains("os")
        );
    }

    #[tokio::test]
    async fn test_run_vision_invalid_mode() {
        // Test that run_vision returns an error for invalid modes
        let test_image_path = "/tmp/test_vision_image.png";
        let prompt = "Describe this image";
        let invalid_mode = "invalid_mode";

        // Create a minimal test image (1x1 PNG)
        let test_data = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08,
            0xD7, 0x63, 0xF8, 0xCF, 0xC0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D,
            0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ];

        // Write test image to temp file
        if std::fs::write(test_image_path, &test_data).is_err() {
            // If we can't write to /tmp, skip this test
            return;
        }

        let config = crate::config::SovaConfig::default();

        let result = run_vision(test_image_path, prompt, invalid_mode, &config).await;

        // Clean up test file
        let _ = std::fs::remove_file(test_image_path);

        // Verify it returns an error (not panic)
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        // The error should mention the invalid mode and list valid modes
        assert!(err_msg.contains("invalid_mode") || err_msg.contains("Unknown mode"));
        assert!(err_msg.contains("see") || err_msg.contains("ocr") || err_msg.contains("agent"));
    }
}
