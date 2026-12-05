use anyhow::Result;
use reqwest::Client;
use serde_json::{json, Value};

fn membus_base() -> String {
    std::env::var("SOV_MEMBUS_URL").unwrap_or_else(|_| "http://127.0.0.1:8100".to_string())
}

/// Post to MemBus /mem/store endpoint
pub async fn run_mem_store(
    namespace: &str,
    content: &str,
    tags: Vec<String>,
    importance: f64,
    source: &str,
) -> Result<Value> {
    let client = Client::new();
    let payload = json!({
        "namespace": namespace,
        "content": content,
        "tags": tags,
        "importance": importance,
        "source": source
    });

    let url = format!("{}/mem/store", membus_base().trim_end_matches('/'));
    let resp = client.post(url).json(&payload).send().await?;
    let result = resp.json::<Value>().await?;
    Ok(result)
}

/// Post to MemBus /mem/query endpoint
pub async fn run_mem_query(namespace: &str, query: &str, top_k: usize) -> Result<Value> {
    let client = Client::new();
    let payload = json!({
        "namespace": namespace,
        "query": query,
        "top_k": top_k
    });

    let url = format!("{}/mem/query", membus_base().trim_end_matches('/'));
    let resp = client.post(url).json(&payload).send().await?;
    let result = resp.json::<Value>().await?;
    Ok(result)
}
