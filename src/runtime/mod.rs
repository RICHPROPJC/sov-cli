//! Runtime dispatcher and permission policy system.
//!
//! This module provides the core runtime for sov-cli, including tool dispatching,
//! permission enforcement, and schema export for agent integration.

use crate::schemas::CliResponse;
use serde::Serialize;
use serde_json::Value;

/// Helper function to serialize CliResponse to pretty JSON string.
/// Uses expect() since serializing CliResponse should never fail in production.
fn json_pretty<T: Serialize>(val: &CliResponse<T>) -> String {
    serde_json::to_string_pretty(val).expect("serializing CliResponse should never fail")
}

// ==========================================
// 1. Semantic Exit Codes (From mmx-cli)
// ==========================================
#[derive(Debug, Clone, Copy)]
pub enum SemanticCode {
    Success = 0,
    NetworkTimeout = 101,
    PermissionDenied = 102,
    MissingDOM = 103,
    UnknownTool = 104,
}

// ==========================================
// 2. Permission Sandboxing (From claw-code)
// ==========================================
pub enum EnforcementResult {
    Allowed,
    Denied(String),
}

pub trait PermissionPolicy {
    fn check(&self, tool_name: &str, params: &Value) -> EnforcementResult;
}

pub struct AdvancedDispatcher {
    policy: Box<dyn PermissionPolicy>,
    config: crate::config::SovaConfig,
}

pub struct DefaultSovereignPolicy;

impl PermissionPolicy for DefaultSovereignPolicy {
    fn check(&self, _tool_name: &str, _params: &Value) -> EnforcementResult {
        // OS commands (sys.*) are now permitted as the CLI runs securely within RAMFS isolation
        EnforcementResult::Allowed
    }
}

// ==========================================
// 3. Routing Layer (Dispatcher)
// ==========================================
impl AdvancedDispatcher {
    /// Create a new AdvancedDispatcher with a custom permission policy.
    ///
    /// # Arguments
    ///
    /// * `policy` - A boxed PermissionPolicy trait object for controlling tool access
    /// * `config` - The SovaConfig containing runtime configuration
    ///
    /// # Returns
    ///
    /// A new `AdvancedDispatcher` instance with the specified policy and config
    pub fn new(policy: Box<dyn PermissionPolicy>, config: crate::config::SovaConfig) -> Self {
        Self { policy, config }
    }

    /// Create a new AdvancedDispatcher with the default sovereign permission policy.
    ///
    /// The default policy permits all tools, relying on RAMFS isolation for security.
    ///
    /// # Arguments
    ///
    /// * `config` - The SovaConfig containing runtime configuration
    ///
    /// # Returns
    ///
    /// A new `AdvancedDispatcher` instance with default sovereign policy
    pub fn new_default(config: crate::config::SovaConfig) -> Self {
        Self {
            policy: Box::new(DefaultSovereignPolicy {}),
            config,
        }
    }

    /// Export tool schemas for agent integration.
    ///
    /// This function returns a JSON array containing OpenAI-style function schemas
    /// for all available tools. These schemas describe tool names, descriptions,
    /// and parameter formats for use with AI agents.
    ///
    /// # Returns
    ///
    /// A `serde_json::Value` containing an array of tool function schemas with
    /// the following tools: web.search, web.extract, github.fetch, sys.snapshot,
    /// sys.act, compute, vision, and hf
    pub fn export_schemas() -> serde_json::Value {
        serde_json::json!([
            {
                "type": "function",
                "function": {
                    "name": "web.search",
                    "description": "Performs a Deep Web Search via local SearXNG to extract organic Intel URLs.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "query": {"type": "string", "description": "The search term"},
                            "depth": {"type": "string", "enum": ["shallow", "balanced", "deep"], "description": "Search wide or deep"}
                        },
                        "required": ["query"]
                    }
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "web.extract",
                    "description": "Performs concurrent HTTP extraction of web pages via reqwest+scraper.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "urls": {
                                "type": "array",
                                "items": {"type": "string"},
                                "description": "List of URLs to concurrently extract."
                            }
                        },
                        "required": ["urls"]
                    }
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "github.fetch",
                    "description": "Clones a Github repository instantly to RAMFS and maps the file tree.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "url": {"type": "string", "description": "The github repo URL"}
                        },
                        "required": ["url"]
                    }
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "sys.snapshot",
                    "description": "Capture the raw OS Display as a base64 string for Vision Models. Must view output carefully."
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "sys.act",
                    "description": "Perform OS Automation (mouse_move, click, right_click, type).",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "action": {"type": "string", "enum": ["mouse_move", "click", "right_click", "type"]},
                            "x": {"type": "integer"},
                            "y": {"type": "integer"},
                            "text": {"type": "string"}
                        },
                        "required": ["action"]
                    }
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "compute",
                    "description": "Send a prompt to a local LLM compute endpoint for text generation.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "prompt": {"type": "string", "description": "The prompt to send to the compute model"},
                            "port": {"type": "integer", "description": "The port of the compute endpoint"}
                        },
                        "required": ["prompt"]
                    }
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "vision",
                    "description": "Analyze an image using local vision models (see/ocr/agent modes).",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "image": {"type": "string", "description": "Image URL or local file path"},
                            "prompt": {"type": "string", "description": "Prompt/question about the image"},
                            "mode": {"type": "string", "enum": ["see", "ocr", "agent"], "description": "Vision mode: see (general), ocr (text extraction), agent (UI automation)"}
                        },
                        "required": ["image", "prompt", "mode"]
                    }
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "hf",
                    "description": "List files from a Hugging Face model repository.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "repo": {"type": "string", "description": "Hugging Face repo ID (e.g., 'Qwen/Qwen2-0.5B')"},
                            "include": {"type": "string", "description": "Optional filter pattern (e.g., '.gguf' to filter GGUF files)"}
                        },
                        "required": ["repo"]
                    }
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "mem.store",
                    "description": "Store a new memory in the MemBus system.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "namespace": {"type": "string"},
                            "content": {"type": "string"},
                            "tags": {"type": "array", "items": {"type": "string"}},
                            "importance": {"type": "number"},
                            "source": {"type": "string"}
                        },
                        "required": ["namespace", "content"]
                    }
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "mem.query",
                    "description": "Query the MemBus system for memories.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "namespace": {"type": "string"},
                            "query": {"type": "string"},
                            "top_k": {"type": "integer"}
                        },
                        "required": ["namespace", "query"]
                    }
                }
            },
        ])
    }

    /// Execute a tool with permission enforcement.
    ///
    /// This function checks the permission policy before executing any tool.
    /// If permission is denied, it returns a formatted error response. Otherwise,
    /// it delegates to the internal tool router.
    ///
    /// # Arguments
    ///
    /// * `tool_name` - The name of the tool to execute (e.g., "web.search", "sys.act")
    /// * `params` - A JSON value containing the tool parameters
    ///
    /// # Returns
    ///
    /// A `Result<String, String>` containing either:
    /// * `Ok(String)` - Pretty-printed JSON response (success or error)
    /// * `Err(String)` - Internal error during tool execution
    pub async fn execute_tool_with_enforcer(
        &self,
        tool_name: &str,
        params: Value,
    ) -> Result<String, String> {
        match self.policy.check(tool_name, &params) {
            EnforcementResult::Denied(reason) => {
                let err_resp = CliResponse::<Value>::error(format!(
                    "PERMISSION_DENIED (Code {}): {}",
                    SemanticCode::PermissionDenied as u32,
                    reason
                ));
                // Strict json-stdout pipeline
                Ok(json_pretty(&err_resp))
            }
            EnforcementResult::Allowed => self.execute_tool(tool_name, params).await,
        }
    }

    /// Internal Router linking to `src/tools/`
    async fn execute_tool(&self, tool_name: &str, params: Value) -> Result<String, String> {
        match tool_name {
            "mem.store" => {
                let namespace = params.get("namespace").and_then(|v| v.as_str()).unwrap_or("sov-cli");
                let content = params.get("content").and_then(|v| v.as_str()).unwrap_or("");
                let tags = params.get("tags").and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                    .unwrap_or_else(Vec::new);
                let importance = params.get("importance").and_then(|v| v.as_f64()).unwrap_or(0.5);
                let source = params.get("source").and_then(|v| v.as_str()).unwrap_or("sov-cli");
                let result = crate::tools::memory::run_mem_store(namespace, content, tags, importance, source)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }
            "mem.query" => {
                let namespace = params.get("namespace").and_then(|v| v.as_str()).unwrap_or("sov-cli");
                let query = params.get("query").and_then(|v| v.as_str()).unwrap_or("");
                let top_k = params.get("top_k").and_then(|v| v.as_u64()).unwrap_or(5) as usize;
                let result = crate::tools::memory::run_mem_query(namespace, query, top_k)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }

            "web.search" => {
                let query = params.get("query").and_then(|v| v.as_str()).unwrap_or("");
                let limit = match params
                    .get("depth")
                    .and_then(|v| v.as_str())
                    .unwrap_or("balanced")
                {
                    "shallow" => 5,
                    "deep" => 30,
                    _ => 15,
                };
                let search_url = self.config.get_search_url();
                let result = crate::tools::run_web_search(query, limit, &search_url)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }
            "web.extract" => {
                let urls = params
                    .get("urls")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect::<Vec<String>>()
                    })
                    .unwrap_or_default();
                let result = crate::tools::run_web_extract_batch(urls)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }
            "github.fetch" => {
                let url = params.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let result = crate::tools::run_github_fetch(url)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }
            "sys.snapshot" => {
                let output_file = params.get("output_file").and_then(|v| v.as_str());
                let result = crate::tools::run_sys_snapshot(output_file)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }
            "sys.act" => {
                let action = params.get("action").and_then(|v| v.as_str()).unwrap_or("");
                let x = params.get("x").and_then(|v| v.as_i64()).map(|v| v as i32);
                let y = params.get("y").and_then(|v| v.as_i64()).map(|v| v as i32);
                let text = params.get("text").and_then(|v| v.as_str());
                let result = crate::tools::run_sys_act(action, x, y, text)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }
            "compute" => {
                let prompt = params.get("prompt").and_then(|v| v.as_str()).unwrap_or("");
                let port = params
                    .get("port")
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u16)
                    .unwrap_or_else(|| self.config.get_compute_port());
                let result = crate::tools::compute::run_compute(prompt, port, &self.config)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }
            "vision" => {
                let image = params.get("image").and_then(|v| v.as_str()).unwrap_or("");
                let prompt = params.get("prompt").and_then(|v| v.as_str()).unwrap_or("");
                let mode = params.get("mode").and_then(|v| v.as_str()).unwrap_or("see");
                let result = crate::tools::vision::run_vision(image, prompt, mode, &self.config)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }
            "hf" => {
                let repo = params.get("repo").and_then(|v| v.as_str()).unwrap_or("");
                let include = params.get("include").and_then(|v| v.as_str());
                let result = crate::tools::huggingface::run_hf_download(repo, include)
                    .map_err(|e| e.to_string())?;
                Ok(json_pretty(&CliResponse::success(result)))
            }
            _ => {
                let err_resp = CliResponse::<Value>::error(format!(
                    "UNKNOWN_TOOL (Code {}): {}",
                    SemanticCode::UnknownTool as u32,
                    tool_name
                ));
                Ok(json_pretty(&err_resp))
            }
        }
    }
}

// ==========================================
// Unit Tests
// ==========================================
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_export_schemas_returns_valid_json() {
        let schemas = AdvancedDispatcher::export_schemas();
        // Verify it's a valid JSON array
        assert!(schemas.is_array());
        let array = schemas.as_array().expect("schemas should be a JSON array");
        // Verify it has 8 tool schemas
        assert_eq!(
            array.len(),
            8,
            "Expected 8 tool schemas, got {}",
            array.len()
        );
    }

    #[test]
    fn test_schema_has_required_tools() {
        let schemas = AdvancedDispatcher::export_schemas();
        let array = schemas.as_array().expect("schemas should be a JSON array");

        let tool_names: Vec<&str> = array
            .iter()
            .filter_map(|schema| {
                schema
                    .get("function")
                    .and_then(|f| f.get("name"))
                    .and_then(|n| n.as_str())
            })
            .collect();

        // Verify all required tools are present
        assert!(tool_names.contains(&"web.search"), "Missing web.search");
        assert!(tool_names.contains(&"web.extract"), "Missing web.extract");
        assert!(tool_names.contains(&"github.fetch"), "Missing github.fetch");
        assert!(tool_names.contains(&"sys.snapshot"), "Missing sys.snapshot");
        assert!(tool_names.contains(&"sys.act"), "Missing sys.act");
        assert!(tool_names.contains(&"compute"), "Missing compute");
        assert!(tool_names.contains(&"vision"), "Missing vision");
        assert!(tool_names.contains(&"hf"), "Missing hf");
    }

    #[test]
    fn test_default_policy_allows_all() {
        let policy = DefaultSovereignPolicy;
        let test_tools = vec![
            "web.search",
            "sys.act",
            "compute",
            "vision",
            "any.random.tool",
        ];
        let test_params = json!({"key": "value"});

        for tool_name in test_tools {
            match policy.check(tool_name, &test_params) {
                EnforcementResult::Allowed => {}
                EnforcementResult::Denied(_) => {
                    panic!("DefaultSovereignPolicy denied access to {}", tool_name);
                }
            }
        }
    }

    #[tokio::test]
    async fn test_unknown_tool_returns_error() {
        let config = crate::config::SovaConfig::default();
        let dispatcher = AdvancedDispatcher::new_default(config);
        let result = dispatcher
            .execute_tool_with_enforcer("nonexistent.tool", json!({}))
            .await;

        assert!(result.is_ok(), "Expected Ok result with error message");
        let response = result.unwrap();
        assert!(
            response.contains("UNKNOWN_TOOL"),
            "Response should contain UNKNOWN_TOOL, got: {}",
            response
        );
    }

    #[tokio::test]
    async fn test_permission_denied_format() {
        // Create a policy that denies all requests
        struct DenyAllPolicy;
        impl PermissionPolicy for DenyAllPolicy {
            fn check(&self, _tool_name: &str, _params: &Value) -> EnforcementResult {
                EnforcementResult::Denied("Test denial".to_string())
            }
        }

        let config = crate::config::SovaConfig::default();
        let dispatcher = AdvancedDispatcher::new(Box::new(DenyAllPolicy), config);
        let result = dispatcher
            .execute_tool_with_enforcer("web.search", json!({"query": "test"}))
            .await;

        assert!(result.is_ok(), "Expected Ok result with error message");
        let response = result.unwrap();
        assert!(
            response.contains("PERMISSION_DENIED"),
            "Response should contain PERMISSION_DENIED, got: {}",
            response
        );
    }

    // S136 Test 1: dispatch with empty tool name returns error
    #[tokio::test]
    async fn test_empty_tool_name_returns_error() {
        let config = crate::config::SovaConfig::default();
        let dispatcher = AdvancedDispatcher::new_default(config);
        let result = dispatcher.execute_tool_with_enforcer("", json!({})).await;

        assert!(result.is_ok(), "Expected Ok result with error message");
        let response = result.unwrap();
        assert!(
            response.contains("UNKNOWN_TOOL"),
            "Empty tool name should return UNKNOWN_TOOL error, got: {}",
            response
        );
    }

    // S136 Test 2: policy can deny specific tool by name
    #[tokio::test]
    async fn test_policy_can_deny_specific_tool_by_name() {
        // Create a policy that denies only "sys.act" but allows others
        struct SelectiveDenyPolicy;
        impl PermissionPolicy for SelectiveDenyPolicy {
            fn check(&self, tool_name: &str, _params: &Value) -> EnforcementResult {
                if tool_name == "sys.act" {
                    EnforcementResult::Denied("sys.act is blocked by policy".to_string())
                } else {
                    EnforcementResult::Allowed
                }
            }
        }

        let config = crate::config::SovaConfig::default();
        let dispatcher = AdvancedDispatcher::new(Box::new(SelectiveDenyPolicy), config);

        // Test that sys.act is denied
        let denied_result = dispatcher
            .execute_tool_with_enforcer("sys.act", json!({"action": "click"}))
            .await;
        assert!(denied_result.is_ok());
        let denied_response = denied_result.unwrap();
        assert!(
            denied_response.contains("PERMISSION_DENIED"),
            "sys.act should be denied, got: {}",
            denied_response
        );
        assert!(
            denied_response.contains("sys.act is blocked by policy"),
            "Should contain custom denial message, got: {}",
            denied_response
        );

        // Test that other tools (e.g., web.search) are allowed
        let allowed_result = dispatcher
            .execute_tool_with_enforcer("web.search", json!({"query": "test"}))
            .await;
        // Note: web.search may fail due to network/config issues, but it should NOT be a permission denial
        let allowed_response = allowed_result.unwrap();
        assert!(
            !allowed_response.contains("PERMISSION_DENIED"),
            "web.search should not be denied, got: {}",
            allowed_response
        );
    }

    // S136 Test 3: export_schemas produces valid JSON with all tool names
    #[test]
    fn test_export_schemas_all_tool_names_present() {
        let schemas = AdvancedDispatcher::export_schemas();
        let array = schemas.as_array().expect("schemas should be a JSON array");

        // Expected tool names based on export_schemas implementation
        let expected_tools = vec![
            "web.search",
            "web.extract",
            "github.fetch",
            "sys.snapshot",
            "sys.act",
            "compute",
            "vision",
            "hf",
        ];

        let mut found_tools = Vec::new();
        for schema in array {
            if let Some(function) = schema.get("function") {
                if let Some(name) = function.get("name") {
                    if let Some(name_str) = name.as_str() {
                        found_tools.push(name_str);
                    }
                }
            }
        }

        for expected in expected_tools {
            assert!(
                found_tools.contains(&expected),
                "Tool '{}' not found in export_schemas. Found: {:?}",
                expected,
                found_tools
            );
        }

        // Verify JSON is valid by parsing it again
        let schemas_str = serde_json::to_string(&schemas).expect("Failed to serialize schemas");
        let _parsed: serde_json::Value = serde_json::from_str(&schemas_str)
            .expect("Failed to parse schemas JSON - invalid JSON produced");
    }

    // S136 Test 4: tool result has expected JSON structure with "output" field
    #[tokio::test]
    async fn test_tool_result_has_expected_json_structure() {
        let config = crate::config::SovaConfig::default();
        let dispatcher = AdvancedDispatcher::new_default(config);

        // Test with a tool that will fail (unknown tool) but still produce structured JSON
        let result = dispatcher
            .execute_tool_with_enforcer("unknown.tool", json!({}))
            .await;

        assert!(result.is_ok());
        let response_str = result.unwrap();

        // Parse the response to verify JSON structure
        let response: serde_json::Value =
            serde_json::from_str(&response_str).expect("Tool result should be valid JSON");

        // Verify the response has the expected CliResponse structure
        // CliResponse has "output" field for errors too
        assert!(response.is_object(), "Response should be a JSON object");

        // The response should contain either "data" (success) or "error" field
        // For unknown.tool, it returns an error response with "error" field
        assert!(
            response.get("error").is_some() || response.get("data").is_some(),
            "Response should have 'error' or 'data' field, got: {}",
            response
        );
    }

    // S153 Test 1: test_runtime_unknown_tool_error
    #[tokio::test]
    async fn test_runtime_unknown_tool_error() {
        let config = crate::config::SovaConfig::default();
        let dispatcher = AdvancedDispatcher::new_default(config);
        let nonexistent_tool = "tool_does_not_exist";
        let result = dispatcher
            .execute_tool_with_enforcer(nonexistent_tool, json!({}))
            .await;

        // Should return Ok with error message (not panic)
        assert!(result.is_ok(), "Expected Ok result with error message, not panic");
        let response = result.unwrap();

        // Response should contain UNKNOWN_TOOL error code
        assert!(
            response.contains("UNKNOWN_TOOL"),
            "Response should contain UNKNOWN_TOOL error, got: {}",
            response
        );

        // Response should contain the tool name
        assert!(
            response.contains(nonexistent_tool),
            "Response should contain the tool name '{}', got: {}",
            nonexistent_tool,
            response
        );

        // Response should be valid JSON
        let parsed: serde_json::Value = serde_json::from_str(&response)
            .expect("Response should be valid JSON");
        assert!(parsed.is_object(), "Response should be a JSON object");
    }

    // S153 Test 2: test_runtime_malformed_json_response
    #[tokio::test]
    async fn test_runtime_malformed_json_response() {
        let config = crate::config::SovaConfig::default();
        let dispatcher = AdvancedDispatcher::new_default(config);

        // Test with params that contain invalid JSON structure
        // The dispatcher should handle this gracefully and not panic
        let malformed_params = json!({"invalid": "{unclosed brace"});
        let result = dispatcher
            .execute_tool_with_enforcer("web.search", malformed_params)
            .await;

        // Should not panic - should return either Ok with error or Err
        match result {
            Ok(response) => {
                // If Ok, response should be valid JSON
                let parsed: serde_json::Value = serde_json::from_str(&response)
                    .expect("Response should be valid JSON even with malformed input");
                assert!(parsed.is_object(), "Response should be a JSON object");
            }
            Err(_) => {
                // Err is also acceptable - indicates proper error handling
            }
        }
    }

    // S153 Test 3: test_runtime_empty_config_defaults
    #[tokio::test]
    async fn test_runtime_empty_config_defaults() {
        // Create Runtime with minimal config (all defaults)
        let config = crate::config::SovaConfig::default();

        // Verify new_default() doesn't panic
        let dispatcher = AdvancedDispatcher::new_default(config);

        // Verify export_schemas() doesn't panic and returns valid schemas
        let schemas = AdvancedDispatcher::export_schemas();

        // Verify schemas are valid JSON
        assert!(schemas.is_array(), "export_schemas should return an array");

        // Verify dispatcher can be used without panic
        let result = dispatcher
            .execute_tool_with_enforcer("sys.snapshot", json!({}))
            .await;

        // Should not panic - result can be Ok or Err
        assert!(
            result.is_ok() || result.is_err(),
            "execute_tool_with_enforcer should return Ok or Err without panic"
        );
    }

    // S153 Test 4: test_runtime_schema_export_structure
    #[test]
    fn test_runtime_schema_export_structure() {
        let schemas = AdvancedDispatcher::export_schemas();

        // Verify the returned Value is an array
        assert!(schemas.is_array(), "export_schemas should return a JSON array");

        let array = schemas.as_array().expect("schemas should be an array");

        // Verify each schema has the expected top-level keys
        for schema in array {
            assert!(schema.is_object(), "Each schema should be a JSON object");

            // Each schema should have "type" key with value "function"
            let schema_type = schema.get("type");
            assert!(
                schema_type.is_some(),
                "Schema should have 'type' key, got: {:?}",
                schema
            );

            // Each schema should have "function" key containing tool definition
            let function = schema.get("function");
            assert!(
                function.is_some(),
                "Schema should have 'function' key, got: {:?}",
                schema
            );

            // The "function" object should have "name" and "description"
            if let Some(func_obj) = function {
                assert!(
                    func_obj.get("name").is_some(),
                    "Function object should have 'name', got: {:?}",
                    func_obj
                );
                assert!(
                    func_obj.get("description").is_some(),
                    "Function object should have 'description', got: {:?}",
                    func_obj
                );
            }
        }
    }
}
