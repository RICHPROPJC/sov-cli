use anyhow::Result;
use serde_json::Value;

pub async fn run_web_search(query: &str) -> Result<Value> {
    Ok(serde_json::json!({
        "results": [
            {
                "title": "Mock Search Title",
                "url": "https://example.com",
                "snippet": "This is a mock search results for query: "
            }
        ],
        "original_query": query
    }))
}

pub async fn run_github_fetch(_url: &str) -> Result<Value> {
    Ok(serde_json::json!({
        "folder_path": "/tmp/mock_repo",
        "tree": {
            "src": ["main.rs", "lib.rs"],
            "Cargo.toml": null
        }
    }))
}
