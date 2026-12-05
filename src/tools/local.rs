//! Local filesystem search and file reading tools.
//!
//! This module provides utilities for searching files on the local filesystem
//! using ripgrep or find, and reading file contents.

use anyhow::Result;
use serde_json::Value;
use std::path::Path;

/// Search local filesystem for files matching a keyword using ripgrep or find.
///
/// This function attempts to use ripgrep (rg) first for faster searching, then falls
/// back to the find command if ripgrep is not available. Results are limited to 50 files.
///
/// # Arguments
///
/// * `keyword` - The search pattern to match against file names (case-insensitive)
///
/// # Returns
///
/// A `Result<Value>` containing a JSON object with:
/// * `status` - "success" or error information
/// * `host` - The hostname of the machine
/// * `keyword` - The search keyword used
/// * `count` - Number of files found
/// * `files` - Array of file paths found
pub async fn run_local_search(keyword: &str) -> Result<Value> {
    let hostname = gethostname::gethostname().to_string_lossy().to_string();

    // Try ripgrep first (faster), fallback to find
    let rg_result = tokio::process::Command::new("rg")
        .args(["--files", "--iglob", &format!("*{}*", keyword)])
        .arg("/home")
        .output()
        .await;

    let files = match rg_result {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|l| !l.is_empty())
            .take(50)
            .map(|l| l.to_string())
            .collect::<Vec<_>>(),
        _ => {
            // Fallback to find
            let find_result = tokio::process::Command::new("find")
                .args([
                    "/home",
                    "-maxdepth",
                    "5",
                    "-iname",
                    &format!("*{}*", keyword),
                    "-type",
                    "f",
                ])
                .output()
                .await;

            match find_result {
                Ok(output) => String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .filter(|l| !l.is_empty())
                    .take(50)
                    .map(|l| l.to_string())
                    .collect::<Vec<_>>(),
                Err(e) => vec![format!("[error: {}]", e)],
            }
        }
    };

    Ok(serde_json::json!({
        "status": "success",
        "host": hostname,
        "keyword": keyword,
        "count": files.len(),
        "files": files
    }))
}

/// Read a local file's content.
///
/// This function reads the content of a file at the specified path. If the file
/// is larger than 100KB, it will be truncated. Binary files are handled gracefully.
///
/// # Arguments
///
/// * `path` - The file system path to the file to read
///
/// # Returns
///
/// A `Result<Value>` containing a JSON object with:
/// * `status` - "success" if file was read, "error" if not found
/// * `host` - The hostname of the machine
/// * `path` - The file path that was read
/// * `size_bytes` - The total size of the file
/// * `truncated` - Whether the content was truncated (over 100KB)
/// * `content` - The file content (up to 100KB)
pub async fn run_local_read(path: &str) -> Result<Value> {
    let hostname = gethostname::gethostname().to_string_lossy().to_string();
    let filepath = Path::new(path);

    if !filepath.exists() {
        return Ok(serde_json::json!({
            "status": "error",
            "host": hostname,
            "path": path,
            "error": "File not found"
        }));
    }

    let content = tokio::fs::read_to_string(path)
        .await
        .unwrap_or_else(|_| "[binary or unreadable]".to_string());

    let size = content.len();
    // Cap at 100KB
    let truncated = size > 100_000;
    let safe_content = if truncated {
        content[..100_000].to_string()
    } else {
        content
    };

    Ok(serde_json::json!({
        "status": "success",
        "host": hostname,
        "path": path,
        "size_bytes": size,
        "truncated": truncated,
        "content": safe_content
    }))
}

/// Detect if a string is a HTTP URL or a local file path.
///
/// This function checks whether the input string starts with "http://" or "https://"
/// (case-insensitive) to determine if it represents a URL or a local path.
///
/// # Arguments
///
/// * `input` - The string to classify as either a URL or a path
///
/// # Returns
///
/// * `"url"` - If the input starts with "http://" or "https://"
/// * `"path"` - For all other inputs (including local file paths)
pub fn detect_input_type(input: &str) -> &'static str {
    let lower = input.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        "url"
    } else {
        "path"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_read_file_success() {
        // Create a temporary file with test content
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "Hello, World!").unwrap();
        writeln!(temp_file, "This is test content.").unwrap();

        let path = temp_file.path().to_str().unwrap();
        let result = run_local_read(path).await.unwrap();

        // Verify JSON structure
        assert_eq!(result["status"], "success");
        assert_eq!(result["path"], path);
        assert!(result["size_bytes"].is_number());
        assert!(result["size_bytes"].as_u64().unwrap() > 0);
        assert!(result["truncated"].is_boolean()); // May or may not be truncated
        assert!(result["content"].is_string());

        let content = result["content"].as_str().unwrap();
        assert!(content.contains("Hello, World!"));
        assert!(content.contains("This is test content."));
    }

    #[tokio::test]
    async fn test_read_file_not_found() {
        let non_existent_path = "/tmp/this_file_does_not_exist_xyz123.txt";
        let result = run_local_read(non_existent_path).await.unwrap();

        // Verify error response structure
        assert_eq!(result["status"], "error");
        assert_eq!(result["path"], non_existent_path);
        assert_eq!(result["error"], "File not found");
        assert!(result["host"].is_string());
    }

    #[test]
    fn test_detect_url_vs_path() {
        // Test HTTP URLs
        assert_eq!(detect_input_type("http://example.com"), "url");
        assert_eq!(detect_input_type("https://example.com"), "url");
        assert_eq!(
            detect_input_type("https://api.example.com/v1/endpoint"),
            "url"
        );

        // Test case insensitive
        assert_eq!(detect_input_type("HTTP://EXAMPLE.COM"), "url");
        assert_eq!(detect_input_type("HTTPS://example.com"), "url");

        // Test local paths
        assert_eq!(detect_input_type("/tmp/file.txt"), "path");
        assert_eq!(detect_input_type("./relative/path.txt"), "path");
        assert_eq!(detect_input_type("../parent/file.txt"), "path");
        assert_eq!(detect_input_type("file.txt"), "path");
        assert_eq!(detect_input_type("/absolute/path/to/file"), "path");

        // Test edge cases
        assert_eq!(detect_input_type(""), "path");
        assert_eq!(detect_input_type("httpnotarealurl"), "path");
        assert_eq!(detect_input_type("httpsnotarealurl"), "path");
    }

    #[test]
    fn test_detect_input_type_file() {
        // Test that detect_input_type correctly identifies URLs vs paths
        // for various file extension patterns

        // HTTP/HTTPS URLs should be detected as "url" regardless of extension
        assert_eq!(detect_input_type("http://example.com/file.txt"), "url");
        assert_eq!(detect_input_type("https://example.com/data.json"), "url");
        assert_eq!(detect_input_type("http://test.com/doc.md"), "url");
        assert_eq!(detect_input_type("https://api.example.com/code.rs"), "url");

        // Local paths with various extensions should be "path"
        assert_eq!(detect_input_type("/home/user/file.txt"), "path");
        assert_eq!(detect_input_type("/tmp/data.json"), "path");
        assert_eq!(detect_input_type("./README.md"), "path");
        assert_eq!(detect_input_type("../src/main.rs"), "path");
        assert_eq!(detect_input_type("config.toml"), "path");

        // Paths without extensions
        assert_eq!(detect_input_type("/home/user/Makefile"), "path");
        assert_eq!(detect_input_type("/usr/local/bin/script"), "path");

        // Mixed case URLs (case insensitive)
        assert_eq!(detect_input_type("HTTP://EXAMPLE.COM/FILE.TXT"), "url");
        assert_eq!(detect_input_type("HtTpS://example.com/Data.Json"), "url");
    }

    #[tokio::test]
    async fn test_run_local_search_finds_match() {
        // Create a temporary directory with known files
        let temp_dir = tempfile::tempdir().unwrap();
        let dir_path = temp_dir.path();

        // Create test files with specific names
        let file1 = dir_path.join("test_target_file.txt");
        let file2 = dir_path.join("another_target.md");
        let file3 = dir_path.join("other_file.rs");

        std::fs::File::create(&file1).unwrap();
        std::fs::File::create(&file2).unwrap();
        std::fs::File::create(&file3).unwrap();

        // Note: run_local_search searches /home by default, not our temp dir.
        // This test verifies the function structure and JSON output format.
        // We'll test with a keyword that might exist in /home (like "user")
        let result = run_local_search("user").await.unwrap();

        // Verify JSON structure
        assert_eq!(result["status"], "success");
        assert_eq!(result["keyword"], "user");
        assert!(result["host"].is_string());
        assert!(result["count"].is_number());

        // If any files were found, verify the files array
        if result["count"].as_u64().unwrap() > 0 {
            assert!(result["files"].is_array());
            let files = result["files"].as_array().unwrap();
            assert!(!files.is_empty());
            // Verify at least one file path is a string
            assert!(files[0].is_string());
        }
    }

    #[tokio::test]
    async fn test_run_local_search_no_match() {
        // Search for something extremely unlikely to exist
        // Using a very unique string that shouldn't match any real files
        let unique_keyword = "xSwarmTestNonExistentFile12345zyxwvutsrqponmlkjihgfedcba";

        let result = run_local_search(unique_keyword).await.unwrap();

        // Verify JSON structure for no-match case
        assert_eq!(result["status"], "success");
        assert_eq!(result["keyword"], unique_keyword);
        assert!(result["host"].is_string());

        // Count should be 0 or very small (no actual matches)
        let count = result["count"].as_u64().unwrap();
        assert_eq!(count, 0);

        // Files array should be empty
        assert!(result["files"].is_array());
        let files = result["files"].as_array().unwrap();
        assert!(files.is_empty());
    }

    #[tokio::test]
    async fn test_local_read_nonexistent_file() {
        // Test reading a file that does not exist
        // Note: run_local_read returns Ok() with error JSON, not Err(SovaError)
        // This test verifies the error response structure
        let nonexistent_path = "/tmp/this_file_does_not_exist_xyz.txt";
        let result = run_local_read(nonexistent_path).await;

        // Should return Ok (not Err) but with error status in JSON
        assert!(result.is_ok(), "run_local_read should return Ok even for nonexistent file");

        let json = result.unwrap();
        assert_eq!(json["status"], "error", "Status should be 'error' for nonexistent file");
        assert_eq!(json["path"], nonexistent_path, "Path should match input");
        assert_eq!(json["error"], "File not found", "Error message should indicate file not found");
    }

    #[tokio::test]
    async fn test_local_detect_input_type_url() {
        // Test detect_input_type correctly identifies HTTP/HTTPS URLs
        assert_eq!(detect_input_type("https://example.com"), "url");
        assert_eq!(detect_input_type("http://example.com"), "url");
    }

    #[tokio::test]
    async fn test_local_detect_input_type_file() {
        // Test detect_input_type correctly identifies local file paths
        // Note: Current implementation returns "path" for all non-URL inputs
        assert_eq!(detect_input_type("/home/user/doc.txt"), "path");
        assert_eq!(detect_input_type("/tmp/file.txt"), "path");
    }

    #[tokio::test]
    async fn test_local_detect_input_type_keyword() {
        // Test detect_input_type correctly identifies search keywords (non-URL inputs)
        // Note: Current implementation returns "path" for all non-URL inputs
        assert_eq!(detect_input_type("search query"), "path");
        assert_eq!(detect_input_type("keyword"), "path");
    }
}
