//! Local LLM compute tool for text generation.
//!
//! This module provides integration with local LLM endpoints (OpenAI-compatible API)
//! for text generation, supporting both regular and streaming responses.

use anyhow::Result;
use futures::StreamExt;
use serde_json::Value;

use crate::error::SovaError;

/// Parse response content from chat completion API response
fn parse_response_content(json: &Value) -> String {
    let msg = &json["choices"][0]["message"];
    let content = msg["content"].as_str().unwrap_or("");
    let reasoning = msg["reasoning_content"].as_str().unwrap_or("");

    if !content.is_empty() {
        content.to_string()
    } else if !reasoning.is_empty() {
        reasoning.to_string()
    } else {
        "[no content]".to_string()
    }
}

pub async fn run_compute(
    prompt: &str,
    port: u16,
    config: &crate::config::SovaConfig,
) -> Result<Value> {
    let timeout = config.get_request_timeout();

    let client = reqwest::Client::new();
    let base = format!("http://127.0.0.1:{}", port);

    // Auto-detect model name
    let model = match detect_model(&client, &base).await {
        Some(m) => m,
        None => "default".to_string(),
    };

    let url = format!("{}/v1/chat/completions", base);
    let body = serde_json::json!({
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
        "max_tokens": 4096
    });

    let resp = client
        .post(&url)
        .json(&body)
        .timeout(std::time::Duration::from_secs(timeout))
        .send()
        .await;

    match resp {
        Ok(r) => {
            let json: Value = r.json().await.map_err(|e| {
                SovaError::NetworkError(format!("Failed to parse response JSON: {}", e))
            })?;

            // Check for API error
            if json.get("error").is_some() || json.get("message").is_some() {
                let err = json["error"]
                    .as_str()
                    .or(json["message"].as_str())
                    .unwrap_or("unknown error");
                return Ok(serde_json::json!({"status": "error", "port": port, "error": err}));
            }

            let response = parse_response_content(&json);

            // Extract reasoning flag for response metadata
            let msg = &json["choices"][0]["message"];
            let reasoning = msg["reasoning_content"].as_str().unwrap_or("");

            Ok(serde_json::json!({
                "status": "success",
                "port": port,
                "model": model,
                "response": response,
                "has_reasoning": !reasoning.is_empty()
            }))
        }
        Err(e) => {
            let err_msg = SovaError::NetworkError(format!("Connection failed: {}", e)).to_string();
            Ok(serde_json::json!({"status": "error", "port": port, "error": err_msg}))
        }
    }
}

async fn detect_model(client: &reqwest::Client, base: &str) -> Option<String> {
    let url = format!("{}/v1/models", base);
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

/// Run compute with streaming output (SSE)
pub async fn run_compute_stream(
    prompt: &str,
    port: u16,
    config: &crate::config::SovaConfig,
) -> Result<Value> {
    let timeout = config.get_request_timeout();
    let client = reqwest::Client::new();
    let base = format!("http://127.0.0.1:{}", port);

    // Auto-detect model name
    let model = match detect_model(&client, &base).await {
        Some(m) => m,
        None => "default".to_string(),
    };

    let url = format!("{}/v1/chat/completions", base);
    let body = serde_json::json!({
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
        "max_tokens": 4096,
        "stream": true
    });

    let resp = client
        .post(&url)
        .json(&body)
        .timeout(std::time::Duration::from_secs(timeout))
        .send()
        .await;

    match resp {
        Ok(r) => {
            if !r.status().is_success() {
                let err_msg = SovaError::NetworkError(format!("HTTP {}", r.status())).to_string();
                return Ok(serde_json::json!({"status": "error", "port": port, "error": err_msg}));
            }

            let mut stream = r.bytes_stream();
            let mut full_content = String::new();
            let mut chunk_count = 0;

            while let Some(chunk_result) = stream.next().await {
                match chunk_result {
                    Ok(chunk) => {
                        let chunk_str = String::from_utf8_lossy(&chunk);
                        for line in chunk_str.lines() {
                            if let Some(data) = line.strip_prefix("data: ") {
                                if data == "[DONE]" {
                                    continue;
                                }
                                if let Ok(json) = serde_json::from_str::<Value>(data) {
                                    if let Some(delta) =
                                        json["choices"].get(0).and_then(|c| c.get("delta"))
                                    {
                                        if let Some(content) =
                                            delta.get("content").and_then(|c| c.as_str())
                                        {
                                            full_content.push_str(content);
                                            chunk_count += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        let err_msg =
                            SovaError::NetworkError(format!("Stream error: {}", e)).to_string();
                        return Ok(
                            serde_json::json!({"status": "error", "port": port, "error": err_msg}),
                        );
                    }
                }
            }

            Ok(serde_json::json!({
                "status": "ok",
                "content": full_content,
                "chunks": chunk_count
            }))
        }
        Err(e) => {
            let err_msg = SovaError::NetworkError(format!("Connection failed: {}", e)).to_string();
            Ok(serde_json::json!({"status": "error", "port": port, "error": err_msg}))
        }
    }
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
    async fn test_detect_model_success() {
        let mut server = setup_mock_server().await;
        let mock = server
            .mock("GET", "/v1/models")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"data":[{"id":"test-model"}]}"#)
            .create_async()
            .await;

        let client = reqwest::Client::new();
        let result = detect_model(&client, &server.url()).await;

        mock.assert_async().await;
        assert_eq!(result, Some("test-model".to_string()));
    }

    #[tokio::test]
    async fn test_detect_model_empty_response() {
        let mut server = setup_mock_server().await;
        let mock = server
            .mock("GET", "/v1/models")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"data":[]}"#)
            .create_async()
            .await;

        let client = reqwest::Client::new();
        let result = detect_model(&client, &server.url()).await;

        mock.assert_async().await;
        assert_eq!(result, None);
    }

    #[tokio::test]
    async fn test_parse_response_content_normal() {
        let json = serde_json::json!({
            "choices": [{
                "message": {
                    "content": "Test response content",
                    "reasoning_content": ""
                }
            }]
        });
        let result = parse_response_content(&json);
        assert_eq!(result, "Test response content");
    }

    #[tokio::test]
    async fn test_parse_response_content_reasoning() {
        let json = serde_json::json!({
            "choices": [{
                "message": {
                    "content": "",
                    "reasoning_content": "This is my reasoning process"
                }
            }]
        });
        let result = parse_response_content(&json);
        assert_eq!(result, "This is my reasoning process");
    }

    #[tokio::test]
    async fn test_parse_response_content_both_present() {
        // When both content and reasoning_content are present, content takes precedence
        let json = serde_json::json!({
            "choices": [{
                "message": {
                    "content": "Main response",
                    "reasoning_content": "Hidden reasoning"
                }
            }]
        });
        let result = parse_response_content(&json);
        assert_eq!(result, "Main response");
    }

    #[tokio::test]
    async fn test_parse_response_content_missing_fields() {
        // Test with completely missing content/reasoning fields
        let json = serde_json::json!({
            "choices": [{
                "message": {}
            }]
        });
        let result = parse_response_content(&json);
        assert_eq!(result, "[no content]");
    }

    #[tokio::test]
    async fn test_parse_response_content_empty() {
        let json = serde_json::json!({
            "choices": [{
                "message": {
                    "content": "",
                    "reasoning_content": ""
                }
            }]
        });
        let result = parse_response_content(&json);
        assert_eq!(result, "[no content]");
    }

    #[tokio::test]
    async fn test_detect_model_timeout() {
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
        let result = detect_model(&client, &server.url()).await;

        mock.assert_async().await;
        assert_eq!(result, None);
    }

    #[tokio::test]
    async fn test_run_compute_stream_success() {
        let mut server = setup_mock_server().await;

        // Mock streaming response with multiple SSE chunks
        let sse_body = r#"data: {"choices":[{"delta":{"content":"Hello"}}]}

data: {"choices":[{"delta":{"content":" world"}}]}

data: {"choices":[{"delta":{"content":"!"}}]}

data: [DONE]

"#;

        let mock = server
            .mock("POST", "/v1/chat/completions")
            .match_body(mockito::Matcher::PartialJson(
                serde_json::json!({"stream": true}),
            ))
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(sse_body)
            .create_async()
            .await;

        // Mock models endpoint for detect_model
        server
            .mock("GET", "/v1/models")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"data":[{"id":"test-model"}]}"#)
            .create_async()
            .await;

        let config = crate::config::SovaConfig::default();
        let url = server.url();
        let port = url.split(':').next_back().unwrap().parse::<u16>().unwrap();
        let result = run_compute_stream("test", port, &config).await;

        mock.assert_async().await;
        let json = result.unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["content"], "Hello world!");
        assert_eq!(json["chunks"], 3);
    }

    #[tokio::test]
    async fn test_run_compute_stream_requests_streaming() {
        let mut server = setup_mock_server().await;

        let mock = server
            .mock("POST", "/v1/chat/completions")
            .match_body(mockito::Matcher::PartialJson(
                serde_json::json!({"stream": true}),
            ))
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body("data: [DONE]\n\n")
            .create_async()
            .await;

        server
            .mock("GET", "/v1/models")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"data":[{"id":"test-model"}]}"#)
            .create_async()
            .await;

        let config = crate::config::SovaConfig::default();
        let url = server.url();
        let port = url.split(':').next_back().unwrap().parse::<u16>().unwrap();
        let result = run_compute_stream("test", port, &config).await;

        mock.assert_async().await;
        assert_eq!(result.unwrap()["status"], "ok");
    }

    #[tokio::test]
    async fn test_run_compute_stream_connection_error() {
        let config = crate::config::SovaConfig::default();
        let result = run_compute_stream("test", 9999, &config).await;

        assert_eq!(result.unwrap()["status"], "error");
    }

    #[tokio::test]
    async fn test_run_compute_stream_malformed_sse() {
        let mut server = setup_mock_server().await;

        // Test handling of malformed SSE data (invalid JSON)
        let sse_body = r#"data: {"choices":[{"delta":{"content":"Valid"}}]}

data: invalid json here

data: {"choices":[{"delta":{"content":" data"}}]}

data: [DONE]

"#;

        let mock = server
            .mock("POST", "/v1/chat/completions")
            .match_body(mockito::Matcher::PartialJson(
                serde_json::json!({"stream": true}),
            ))
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(sse_body)
            .create_async()
            .await;

        server
            .mock("GET", "/v1/models")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"data":[{"id":"test-model"}]}"#)
            .create_async()
            .await;

        let config = crate::config::SovaConfig::default();
        let url = server.url();
        let port = url.split(':').next_back().unwrap().parse::<u16>().unwrap();
        let result = run_compute_stream("test", port, &config).await;

        mock.assert_async().await;
        let json = result.unwrap();
        assert_eq!(json["status"], "ok");
        // Should parse valid chunks and skip invalid ones
        assert_eq!(json["content"], "Valid data");
    }

    #[tokio::test]
    async fn test_run_compute_stream_empty_chunks() {
        let mut server = setup_mock_server().await;

        // Test with SSE lines that have no content field
        let sse_body = r#"data: {"choices":[{}]}

data: {"choices":[{"delta":{}}]}

data: {"choices":[{"delta":{"content":"Final"}}]}

data: [DONE]

"#;

        let mock = server
            .mock("POST", "/v1/chat/completions")
            .match_body(mockito::Matcher::PartialJson(
                serde_json::json!({"stream": true}),
            ))
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(sse_body)
            .create_async()
            .await;

        server
            .mock("GET", "/v1/models")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"data":[{"id":"test-model"}]}"#)
            .create_async()
            .await;

        let config = crate::config::SovaConfig::default();
        let url = server.url();
        let port = url.split(':').next_back().unwrap().parse::<u16>().unwrap();
        let result = run_compute_stream("test", port, &config).await;

        mock.assert_async().await;
        let json = result.unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["content"], "Final");
    }
}
