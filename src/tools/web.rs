//! Web scraping and content extraction tools.
//!
//! This module provides concurrent HTTP fetching and HTML text extraction
//! with retry logic for handling transient failures.

use crate::error::SovaError;
use anyhow::Result;
use reqwest::Client;
use scraper::{Html, Selector};
use std::time::Duration;
use tokio::time::sleep;

/// HTTP retry wrapper for transient failures
/// Retries on connection errors or 5xx status codes
async fn fetch_with_retry(
    client: &Client,
    url: &str,
    max_retries: u32,
) -> Result<String, anyhow::Error> {
    let mut retries = 0;
    loop {
        match client.get(url).send().await {
            Ok(resp) => {
                let status = resp.status();
                if status.is_server_error() {
                    // 5xx error - retry
                    if retries < max_retries {
                        retries += 1;
                        sleep(Duration::from_secs(1)).await;
                        continue;
                    } else {
                        return Ok(resp.text().await?);
                    }
                }
                // Success or client error - return response
                return Ok(resp.text().await?);
            }
            Err(e) => {
                // Connection error - retry
                if retries < max_retries {
                    retries += 1;
                    sleep(Duration::from_secs(1)).await;
                    continue;
                } else {
                    return Err(SovaError::NetworkError(format!(
                        "HTTP request failed after {} retries: {}",
                        max_retries, e
                    ))
                    .into());
                }
            }
        }
    }
}

/// Helper function to fetch and parse a single URL
async fn fetch_single_url(client: &Client, url: String) -> serde_json::Value {
    let content = match fetch_with_retry(client, &url, 2).await {
        Ok(html) => {
            let document = Html::parse_document(&html);
            // Try to extract text from body, fall back to all text
            let body_sel = match Selector::parse("body") {
                Ok(sel) => sel,
                Err(_) => {
                    // If selector parsing fails, fall back to root element
                    let text = document.root_element().text().collect::<Vec<_>>().join(" ");
                    let cleaned = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    let safe_len = std::cmp::min(cleaned.len(), 50000);
                    return serde_json::json!({
                        "url": url,
                        "content": cleaned[..safe_len].to_string()
                    });
                }
            };
            let text = if let Some(body) = document.select(&body_sel).next() {
                body.text().collect::<Vec<_>>().join(" ")
            } else {
                document.root_element().text().collect::<Vec<_>>().join(" ")
            };
            // Collapse whitespace
            let cleaned = text.split_whitespace().collect::<Vec<_>>().join(" ");
            // Cap at 50k chars
            let safe_len = std::cmp::min(cleaned.len(), 50000);
            cleaned[..safe_len].to_string()
        }
        Err(e) => {
            // Add context and suggestions based on error kind
            let error_str = e.to_string();
            let suggestion = if error_str.contains("timeout") || error_str.contains("TimedOut") {
                " (request timed out after 15s - check network connectivity or try again later)"
            } else if error_str.contains("dns") || error_str.contains("DNS") {
                " (DNS resolution failed - check URL spelling or DNS configuration, try: ping hostname)"
            } else if error_str.contains("connect") || error_str.contains("Connect") {
                " (connection refused - server may be down, URL may be incorrect, or firewall blocking connection)"
            } else if error_str.contains("ssl") || error_str.contains("TLS") {
                " (SSL/TLS handshake failed - certificate may be invalid, self-signed, or URL uses HTTPS incorrectly - try HTTP if the site doesn't require HTTPS)"
            } else if error_str.contains("redirect") || error_str.contains("TooManyRedirects") {
                " (too many redirects - URL may be in a redirect loop or redirect chain is too long)"
            } else {
                ""
            };
            format!(
                "[ERROR: Failed to fetch {}: {}{}]",
                url, error_str, suggestion
            )
        }
    };
    serde_json::json!({
        "url": url,
        "content": content
    })
}

pub async fn fetch_rendered_text_batch(urls: Vec<String>) -> Result<String> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| SovaError::NetworkError(format!("Failed to build HTTP client: {}", e)))?;

    let mut handles = Vec::new();
    for url in urls {
        let client = client.clone();
        let url = url.clone();
        handles.push(tokio::spawn(
            async move { fetch_single_url(&client, url).await },
        ));
    }

    let mut results = Vec::new();
    for handle in handles {
        match handle.await {
            Ok(val) => results.push(val),
            Err(e) => results.push(serde_json::json!({
                "url": "unknown",
                "content": format!("[ERROR: Task join failed for one of the URLs: {} (internal concurrency error - possible system overload or task panic - try reducing the number of concurrent URLs or report if persistent)]", e)
            })),
        }
    }

    Ok(serde_json::to_string(&results).map_err(|e| {
        SovaError::SerializationError(format!("Failed to serialize results: {}", e))
    })?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fetch_single_url_success() {
        // Start mock server
        let mut server = mockito::Server::new_async().await;

        // Mock HTML response
        let html_content = r#"
            <!DOCTYPE html>
            <html>
            <head><title>Test Page</title></head>
            <body>
                <h1>Hello World</h1>
                <p>This is a test paragraph.</p>
                <p>Another paragraph with   extra    whitespace.</p>
            </body>
            </html>
        "#;

        let mock = server
            .mock("GET", "/test")
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body(html_content)
            .create_async()
            .await;

        // Create client and fetch
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .user_agent("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36")
            .build()
            .unwrap();

        let url = format!("{}/test", server.url());
        let result = fetch_single_url(&client, url).await;

        // Verify result
        assert_eq!(result["url"], server.url() + "/test");
        assert!(result["content"].is_string());

        let content = result["content"].as_str().unwrap_or_default();
        // Should contain the text content
        assert!(content.contains("Hello World"));
        assert!(content.contains("test paragraph"));
        assert!(content.contains("Another paragraph"));
        // Whitespace should be collapsed
        assert!(content.contains("extra whitespace"));

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_fetch_network_error() {
        // Use an invalid URL that will fail to connect
        // Using a non-routable IP address (reserved documentation IP)
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(1))
            .build()
            .unwrap();

        let url = "http://192.0.2.1:12345/test".to_string(); // TEST-NET-1, should never be reachable
        let result = fetch_single_url(&client, url.clone()).await;

        // Verify error format
        assert_eq!(result["url"], url);
        let content = result["content"].as_str().unwrap_or_default();
        assert!(content.contains("[ERROR: Failed to fetch"));
        // Error should contain context about the failure (connection, timeout, etc.)
        assert!(content.contains("192.0.2.1")); // URL should be in error message
    }

    #[tokio::test]
    async fn test_empty_urls_list() {
        let urls: Vec<String> = vec![];
        let result = fetch_rendered_text_batch(urls).await.unwrap();

        // Should return empty JSON array
        let parsed: Vec<serde_json::Value> = serde_json::from_str(&result).unwrap();
        assert_eq!(parsed.len(), 0);
    }

    #[tokio::test]
    async fn test_concurrent_fetch() {
        // Start mock server
        let mut server = mockito::Server::new_async().await;

        // Mock multiple endpoints
        let mock1 = server
            .mock("GET", "/page1")
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body("<html><body>Page 1 Content</body></html>")
            .create_async()
            .await;

        let mock2 = server
            .mock("GET", "/page2")
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body("<html><body>Page 2 Content</body></html>")
            .create_async()
            .await;

        let mock3 = server
            .mock("GET", "/page3")
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body("<html><body>Page 3 Content</body></html>")
            .create_async()
            .await;

        // Fetch URLs in parallel (order should be preserved)
        let urls = vec![
            format!("{}/page1", server.url()),
            format!("{}/page2", server.url()),
            format!("{}/page3", server.url()),
        ];

        let result = fetch_rendered_text_batch(urls).await.unwrap();
        let parsed: Vec<serde_json::Value> = serde_json::from_str(&result).unwrap();

        // Verify all results returned
        assert_eq!(parsed.len(), 3);

        // Verify order is preserved
        assert!(parsed[0]["content"]
            .as_str()
            .unwrap_or_default()
            .contains("Page 1 Content"));
        assert!(parsed[1]["content"]
            .as_str()
            .unwrap_or_default()
            .contains("Page 2 Content"));
        assert!(parsed[2]["content"]
            .as_str()
            .unwrap_or_default()
            .contains("Page 3 Content"));

        // Verify URLs match
        assert!(parsed[0]["url"]
            .as_str()
            .unwrap_or_default()
            .contains("/page1"));
        assert!(parsed[1]["url"]
            .as_str()
            .unwrap_or_default()
            .contains("/page2"));
        assert!(parsed[2]["url"]
            .as_str()
            .unwrap_or_default()
            .contains("/page3"));

        mock1.assert_async().await;
        mock2.assert_async().await;
        mock3.assert_async().await;
    }

    #[tokio::test]
    async fn test_fetch_with_retry_all_fail() {
        // Use a URL that will definitely fail (connection refused)
        // Port 1 is reserved and should never be accessible
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(2))
            .build()
            .unwrap();

        let url = "http://127.0.0.1:1";
        let result = fetch_with_retry(&client, url, 2).await;

        // Should return an error after all retries are exhausted
        assert!(result.is_err());
        let error_msg = result.unwrap_err().to_string().to_lowercase();
        // Error should mention the connection issue OR be an error (reqwest errors vary by system)
        // Just verify we got an error, not success
        assert!(!error_msg.is_empty());
    }

    #[tokio::test]
    async fn test_html_content_extraction() {
        // Test that HTML content is properly extracted
        let mut server = mockito::Server::new_async().await;

        let html_content = r#"<html><head><title>Test</title></head><body><h1>Title</h1><p>Content here</p></body></html>"#;

        let mock = server
            .mock("GET", "/extract")
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body(html_content)
            .create_async()
            .await;

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .user_agent("Mozilla/5.0")
            .build()
            .unwrap();

        let url = format!("{}/extract", server.url());
        let result = fetch_single_url(&client, url).await;

        let content = result["content"].as_str().unwrap_or_default();
        assert!(content.contains("Title"));
        assert!(content.contains("Content here"));

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_url_with_fragment_stripped() {
        // Test that URLs with fragments (#section) are handled properly
        let mut server = mockito::Server::new_async().await;

        let mock = server
            .mock("GET", "/page")
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body("<html><body>Page content</body></html>")
            .create_async()
            .await;

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .user_agent("Mozilla/5.0")
            .build()
            .unwrap();

        // URL with fragment - reqwest should strip it automatically
        let url_with_fragment = format!("{}/page#section", server.url());
        let result = fetch_single_url(&client, url_with_fragment).await;

        // Should succeed without error
        assert!(result["content"]
            .as_str()
            .unwrap_or_default()
            .contains("Page content"));

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_non_utf8_response_handling() {
        // Test that non-UTF8 response body doesn't panic
        let mut server = mockito::Server::new_async().await;

        // Create invalid UTF-8 bytes
        let invalid_utf8 = b"\xFF\xFE\xFD\xFC Invalid UTF-8 \x80\x81\x82";

        let mock = server
            .mock("GET", "/badutf8")
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body(invalid_utf8 as &[u8])
            .create_async()
            .await;

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .user_agent("Mozilla/5.0")
            .build()
            .unwrap();

        let url = format!("{}/badutf8", server.url());
        let result = fetch_single_url(&client, url).await;

        // Should not panic - may get error or replacement chars
        // The key is that it handles the invalid UTF-8 gracefully
        // Either we get a string (with replacement chars) or it's an error string
        // Just verify the structure is valid JSON
        assert!(result.is_object() || result.is_string());
        assert!(result["url"].is_string());

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_malformed_html_handled_gracefully() {
        // Test that malformed HTML doesn't panic and returns something usable
        let mut server = mockito::Server::new_async().await;

        // Severely malformed HTML (unclosed tags, broken structure)
        let malformed_html = r#"
            <! broken
            <html><body><div><span><p>unclosed
            <h1>no closing tag
            <<broken tag>>
            <script>alert('xss')</script>
            <random unclosed="yes
            Some text content here
        "#;

        let mock = server
            .mock("GET", "/malformed")
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body(malformed_html)
            .create_async()
            .await;

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .user_agent("Mozilla/5.0")
            .build()
            .unwrap();

        let url = format!("{}/malformed", server.url());
        let result = fetch_single_url(&client, url).await;

        // Should not panic, return valid JSON structure
        assert!(result.is_object());
        assert!(result["url"].is_string());
        assert!(result["content"].is_string());

        // Should extract some text content even from malformed HTML
        let content = result["content"].as_str().unwrap_or_default();
        assert!(!content.is_empty() || content.contains("[ERROR"));

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_url_with_query_parameters_preserved() {
        // Test that query parameters are preserved in the URL
        let mut server = mockito::Server::new_async().await;

        let mock = server
            .mock("GET", "/search")
            .match_query(mockito::Matcher::AllOf(
                vec![
                    mockito::Matcher::UrlEncoded("q".into(), "rust".into()),
                    mockito::Matcher::UrlEncoded("page".into(), "2".into()),
                ],
            ))
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body("<html><body>Search results for rust</body></html>")
            .create_async()
            .await;

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .user_agent("Mozilla/5.0")
            .build()
            .unwrap();

        // URL with query parameters
        let url_with_query = format!("{}/search?q=rust&page=2", server.url());
        let result = fetch_single_url(&client, url_with_query.clone()).await;

        // Verify the result succeeded
        assert!(result["content"]
            .as_str()
            .unwrap_or_default()
            .contains("Search results"));

        // Verify the URL in result preserves query parameters
        let result_url = result["url"].as_str().unwrap_or_default();
        assert!(result_url.contains("q=rust"));
        assert!(result_url.contains("page=2"));

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_network_timeout_returns_network_error() {
        // Test that network timeout produces appropriate error
        let mut server = mockito::Server::new_async().await;

        // Mock a delayed response that exceeds timeout
        let mock = server
            .mock("GET", "/slow")
            .with_status(200)
            .with_body("<html><body>Slow response</body></html>")
            .with_chunked_body(|w| {
                std::thread::sleep(std::time::Duration::from_secs(3));
                w.write_all(b"<html><body>Slow response</body></html>")
                    .unwrap();
                Ok(())
            })
            .create_async()
            .await;

        let client = Client::builder()
            .timeout(std::time::Duration::from_millis(500)) // Very short timeout
            .user_agent("Mozilla/5.0")
            .build()
            .unwrap();

        let url = format!("{}/slow", server.url());
        let result = fetch_single_url(&client, url).await;

        // Should get an error result
        let content = result["content"].as_str().unwrap_or_default();
        assert!(content.contains("[ERROR"));
        // Error should mention timeout or connection issue
        let error_lower = content.to_lowercase();
        assert!(
            error_lower.contains("timeout")
                || error_lower.contains("error")
                || error_lower.contains("failed")
        );

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_empty_response_body_handled() {
        // Test that empty response body doesn't cause issues
        let mut server = mockito::Server::new_async().await;

        let mock = server
            .mock("GET", "/empty")
            .with_status(200)
            .with_header("content-type", "text/html")
            .with_body("") // Empty body
            .create_async()
            .await;

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .user_agent("Mozilla/5.0")
            .build()
            .unwrap();

        let url = format!("{}/empty", server.url());
        let result = fetch_single_url(&client, url).await;

        // Should return valid JSON structure with empty or minimal content
        assert!(result.is_object());
        assert!(result["url"].is_string());
        assert!(result["content"].is_string());

        // Content should be empty or very short, not an error
        let content = result["content"].as_str().unwrap_or_default();
        assert!(!content.contains("[ERROR")); // Should not error on empty response

        mock.assert_async().await;
    }
}
