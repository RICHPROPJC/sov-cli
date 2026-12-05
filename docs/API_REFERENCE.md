# sov-cli API Reference

**Version:** 2.1.0
**Last Updated:** 2026-04-23

This document provides comprehensive API documentation for sov-cli, covering all public modules, types, and functions. It is generated from the source code and intended for developers integrating with or extending sov-cli.

---

## Table of Contents

- [Module Overview](#module-overview)
- [Core Modules](#core-modules)
  - [`cli`](#cli-module---command-line-interface)
  - [`config`](#config-module---configuration-management)
  - [`error`](#error-module---error-handling)
  - [`runtime`](#runtime-module---tool-dispatcher)
  - [`schemas`](#schemas-module---response-wrappers)
  - [`tools`](#tools-module---tool-implementations)
- [Error Types](#error-types)
- [Usage Examples](#usage-examples)

---

## Module Overview

sov-cli is organized into 6 public modules, each with a specific responsibility:

| Module | Purpose | Key Types |
|--------|---------|-----------|
| `cli` | Command-line parsing and dispatch | `Opts`, `Commands` |
| `config` | Configuration file management | `SovaConfig` |
| `error` | Type-safe error handling | `SovaError` |
| `runtime` | Tool dispatcher and permission system | `AdvancedDispatcher` |
| `schemas` | JSON response wrappers | `CliResponse<T>` |
| `tools` | Tool implementations (11 tools) | `run_*` functions |

---

## Core Modules

### `cli` Module - Command Line Interface

**Purpose:** Parses command-line arguments using clap and dispatches to appropriate handlers.

#### Public Types

##### `Opts` Struct
The top-level command-line options struct.

```rust
pub struct Opts {
    pub command: Commands,
    pub port: Option<u16>,
    pub timeout: u64,
    pub config: Option<String>,
    pub json: bool,
    pub verbose: bool,
    pub quiet: bool,
    pub output: String,
}
```

**Fields:**
- `command` - The subcommand to execute (see `Commands` enum)
- `port` - Optional override for model service port (default: from config)
- `timeout` - Request timeout in seconds (default: 30)
- `config` - Optional path to config file (default: `~/.sov-cli.toml`)
- `json` - Output as formatted JSON with CliResponse wrapper
- `verbose` - Enable debug output to stderr
- `quiet` - Suppress non-essential output (including error hints)
- `output` - Output format: "json" (default) or "plain"

##### `Commands` Enum
All available subcommands.

```rust
pub enum Commands {
    Search { query: String, depth: String },
    Read { path: String },
    Compute { prompt: String },
    Vision { image: String, prompt: String, mode: String },
    Act { command: String },
    Github { repo: String },
    Hf { repo: String, include: Option<String> },
    Snapshot { vision_mode: String, vision_prompt: Option<String> },
    Config { key: Option<String>, value: Option<String>, delete: Option<String> },
    Completion { shell: String },
    Tools,
    Version,
    Doctor { verbose: bool },
    ConfigValidate,
}
```

**Subcommands:**
- `Search` - Web search via SearXNG (depth: shallow|balanced|deep)
- `Read` - Read URL or local file (auto-detects)
- `Compute` - Run LLM inference
- `Vision` - Analyze image (modes: see|ocr|agent)
- `Act` - Execute shell command
- `Github` - Clone and map GitHub repository
- `Hf` - List HuggingFace model files
- `Snapshot` - Capture screenshot with optional vision analysis
- `Config` - View/modify/delete configuration
- `Completion` - Generate shell completions
- `Tools` - List all runtime tool schemas
- `Version` - Show version and build info
- `Doctor` - Health check for service endpoints
- `ConfigValidate` - Validate configuration values

#### Public Functions

##### `dispatch()`
Main command dispatcher. Routes CLI commands to appropriate tool implementations.

```rust
pub async fn dispatch(
    opts: Opts,
    config: &SovaConfig,
    config_path: Option<String>,
) -> anyhow::Result<Value>
```

**Parameters:**
- `opts` - Parsed command-line options
- `config` - Configuration object
- `config_path` - Optional custom config path for updates

**Returns:** `Result<serde_json::Value, anyhow::Error>`

**Example:**
```rust
use sov_cli::cmd::{Opts, Commands};

let opts = Opts::try_parse_from(["sov-cli", "version"])?;
let config = SovaConfig::load();
let result = dispatch(opts, &config, None).await?;
```

---

### `config` Module - Configuration Management

**Purpose:** Manages configuration file loading, saving, validation, and default values.

#### Public Types

##### `SovaConfig` Struct
Configuration structure for sov-cli.

```rust
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct SovaConfig {
    pub targets: HashMap<String, String>,
    pub search_url: Option<String>,
    pub vision_see_port: Option<u16>,
    pub vision_ocr_port: Option<u16>,
    pub vision_agent_port: Option<u16>,
    pub compute_port: Option<u16>,
    pub request_timeout: Option<u64>,
}
```

**Fields:**
- `targets` - Named target hosts (name -> address mapping)
- `search_url` - SearXNG instance URL (default: `http://127.0.0.1:8889`)
- `vision_see_port` - Vision see service port (default: 8086)
- `vision_ocr_port` - Vision OCR service port (default: 8086)
- `vision_agent_port` - Vision agent service port (default: 8088)
- `compute_port` - Compute service port (default: 8087)
- `request_timeout` - HTTP request timeout in seconds (default: 30)

#### Public Methods

##### `load()`
Loads configuration from default path (`~/.sov-cli.toml`).

```rust
pub fn load() -> Self
```

**Returns:** `SovaConfig` with loaded or default values

##### `load_from_path()`
Loads configuration from a specific file path.

```rust
pub fn load_from_path(path: PathBuf) -> Self
```

**Parameters:**
- `path` - Path to TOML configuration file

**Returns:** `SovaConfig` with loaded or default values

**Note:** Returns default config if file doesn't exist or is invalid.

##### `config_path()`
Returns the default configuration file path.

```rust
pub fn config_path() -> PathBuf
```

**Returns:** Path to `~/.sov-cli.toml` (or `/root/.sov-cli.toml` if home dir unknown)

##### `resolve_target()`
Looks up a named target in the targets map.

```rust
pub fn resolve_target(&self, name: &str) -> Option<&String>
```

**Parameters:**
- `name` - Target name to look up

**Returns:** `Some(&String)` with address if found, `None` otherwise

##### `all_targets()`
Returns all configured targets.

```rust
pub fn all_targets(&self) -> &HashMap<String, String>
```

**Returns:** Reference to the targets HashMap

##### Getter Methods
Get configured values with defaults.

```rust
pub fn get_search_url(&self) -> String        // Default: "http://127.0.0.1:8889"
pub fn get_vision_see_port(&self) -> u16      // Default: 8086
pub fn get_vision_ocr_port(&self) -> u16      // Default: 8086
pub fn get_vision_agent_port(&self) -> u16    // Default: 8088
pub fn get_compute_port(&self) -> u16         // Default: 8087
pub fn get_request_timeout(&self) -> u64      // Default: 30
```

##### `save()`
Saves current configuration to default path.

```rust
pub fn save(&self) -> anyhow::Result<()>
```

##### `save_to_path()`
Saves configuration to a specific path.

```rust
pub fn save_to_path(&self, path: PathBuf) -> anyhow::Result<()>
```

##### `validate()`
Validates configuration values.

```rust
pub fn validate(&self) -> Vec<String>
```

**Returns:** Empty vector if valid, vector of error messages otherwise

**Validation Rules:**
- Ports must be > 0 (cannot be zero)
- `search_url` must start with `http://` or `https://`
- `request_timeout` must be > 0

---

### `error` Module - Error Handling

**Purpose:** Provides type-safe error handling with the `SovaError` enum.

#### Public Types

##### `SovaError` Enum
Main error type for sov-cli.

```rust
#[derive(Error, Debug)]
pub enum SovaError {
    #[error("Config error: {0}")]
    ConfigError(String),

    #[error("Tool error in '{tool}': {message}")]
    ToolError { tool: String, message: String },

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),
}
```

**Variants:**
- `ConfigError` - Configuration loading, parsing, or validation errors
- `ToolError` - Tool execution errors (includes tool name and message)
- `NetworkError` - HTTP request failures, timeouts
- `ValidationError` - Input validation failures
- `SerializationError` - JSON/TOML serialization errors

**Usage:**
```rust
use sov_cli::error::SovaError;

// Create errors
let err = SovaError::ConfigError("failed to load".to_string());
let err = SovaError::ToolError {
    tool: "vision".to_string(),
    message: "timeout".to_string(),
};

// Convert to anyhow::Error
let anyhow_err: anyhow::Error = err.into();
```

---

### `runtime` Module - Tool Dispatcher

**Purpose:** Core runtime for tool dispatching with permission enforcement and schema export.

#### Public Types

##### `SemanticCode` Enum
Semantic exit codes for different error conditions.

```rust
#[derive(Debug, Clone, Copy)]
pub enum SemanticCode {
    Success = 0,
    NetworkTimeout = 101,
    PermissionDenied = 102,
    MissingDOM = 103,
    UnknownTool = 104,
}
```

##### `EnforcementResult` Enum
Permission check result.

```rust
pub enum EnforcementResult {
    Allowed,
    Denied(String),
}
```

##### `PermissionPolicy` Trait
Trait for implementing permission policies.

```rust
pub trait PermissionPolicy {
    fn check(&self, tool_name: &str, params: &Value) -> EnforcementResult;
}
```

##### `AdvancedDispatcher` Struct
Main dispatcher with permission enforcement.

```rust
pub struct AdvancedDispatcher {
    policy: Box<dyn PermissionPolicy>,
    config: SovaConfig,
}
```

#### Public Methods

##### `new()`
Creates dispatcher with custom permission policy.

```rust
pub fn new(policy: Box<dyn PermissionPolicy>, config: SovaConfig) -> Self
```

##### `new_default()`
Creates dispatcher with default sovereign policy (allows all tools).

```rust
pub fn new_default(config: SovaConfig) -> Self
```

##### `export_schemas()`
Exports OpenAI-style function schemas for all available tools.

```rust
pub fn export_schemas() -> serde_json::Value
```

**Returns:** JSON array of tool function schemas

**Available Tools:**
- `web.search` - Deep web search via SearXNG
- `web.extract` - Concurrent HTTP text extraction
- `github.fetch` - Clone GitHub repo to RAMFS
- `sys.snapshot` - Capture OS display as base64
- `sys.act` - OS automation (mouse, keyboard)
- `compute` - LLM text generation
- `vision` - Image analysis (see/ocr/agent modes)
- `hf` - List HuggingFace model files

##### `execute_tool_with_enforcer()`
Executes tool with permission enforcement.

```rust
pub async fn execute_tool_with_enforcer(
    &self,
    tool_name: &str,
    params: Value,
) -> Result<String, String>
```

**Parameters:**
- `tool_name` - Tool identifier (e.g., "web.search")
- `params` - Tool parameters as JSON value

**Returns:** Pretty-printed JSON response string

---

### `schemas` Module - Response Wrappers

**Purpose:** Standard JSON response format for all CLI operations.

#### Public Types

##### `CliResponse<T>` Struct
Standard response wrapper.

```rust
#[derive(Serialize, Deserialize, Debug)]
pub struct CliResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
```

**Fields:**
- `success` - Boolean indicating operation success
- `data` - Optional payload on success
- `error` - Optional error message on failure

**Note:** Fields are omitted from JSON when `None`.

#### Public Methods

##### `success()`
Creates a successful response.

```rust
pub fn success(data: T) -> Self
```

##### `error()`
Creates an error response.

```rust
pub fn error(msg: String) -> Self
```

**Usage:**
```rust
use sov_cli::schemas::CliResponse;

// Success response
let resp = CliResponse::success(json!({"result": "ok"}));
// {"success":true,"data":{"result":"ok"}}

// Error response
let resp: CliResponse<()> = CliResponse::error("failed".to_string());
// {"success":false,"error":"failed"}
```

---

### `tools` Module - Tool Implementations

**Purpose:** Implements all available tools (web search, GitHub, vision, etc.).

#### Tool Functions

##### `run_web_search()`
Performs web search using SearXNG.

```rust
pub async fn run_web_search(
    query: &str,
    limit: usize,
    search_url: &str,
) -> Result<serde_json::Value, anyhow::Error>
```

**Parameters:**
- `query` - Search query string
- `limit` - Max results (5=shallow, 15=balanced, 30=deep)
- `search_url` - SearXNG instance URL

##### `run_web_extract_batch()`
Extracts text from multiple URLs concurrently.

```rust
pub async fn run_web_extract_batch(
    urls: Vec<String>
) -> Result<serde_json::Value, anyhow::Error>
```

##### `run_github_fetch()`
Clones GitHub repo and maps file structure.

```rust
pub async fn run_github_fetch(
    url: &str
) -> Result<serde_json::Value, anyhow::Error>
```

**Note:** Runs in blocking task to avoid blocking async runtime.

##### `run_sys_snapshot()`
Captures system state as JSON.

```rust
pub async fn run_sys_snapshot() -> Result<serde_json::Value, anyhow::Error>
```

##### `run_sys_act()`
Performs system action (mouse, keyboard).

```rust
pub async fn run_sys_act(
    action: &str,
    x: Option<i32>,
    y: Option<i32>,
    text: Option<&str>,
) -> Result<serde_json::Value, anyhow::Error>
```

**Actions:** "mouse_move", "click", "right_click", "type"

#### Tool Submodules

Each tool has its own submodule with additional APIs:

##### `compute` - LLM Inference
```rust
pub async fn run_compute(
    prompt: &str,
    port: u16,
    config: &crate::config::SovaConfig,
) -> Result<Value>
```

**Returns:**
```json
{
  "status": "success",
  "port": 8087,
  "model": "auto-detected-model-name",
  "response": "Generated text from LLM...",
  "has_reasoning": false
}
```

**Note:** Auto-detects model from `/v1/models` endpoint.

##### `vision` - Image Analysis
```rust
pub async fn run_vision(
    image_input: &str,
    prompt: &str,
    mode: &str,
    config: &crate::config::SovaConfig,
) -> Result<serde_json::Value, anyhow::Error>
```

**Parameters:**
- `image_input` - Image URL or local file path (supports `http://`, `https://`, or file paths)
- `prompt` - Question or instruction about the image
- `mode` - Vision mode: `"see"` (general), `"ocr"` (text extraction), `"agent"` (UI automation)
- `config` - Configuration reference

**Vision Backends:**
- `see` - Port 8086, general image description
- `ocr` - Port 8086, optimized for text extraction with OCR prompt prefix
- `agent` - Port 8088, UI automation analysis

##### `shell` - Shell Command Execution
```rust
pub async fn run_shell_exec(
    command: &str,
    timeout_secs: u64
) -> Result<Value>
```

**Returns:**
```json
{
  "status": "success",
  "host": "hostname",
  "command": "ls -la",
  "exit_code": 0,
  "stdout": "command output...",
  "stderr": "",
  "truncated": false
}
```

**Features:**
- Executes via `sh -c`
- Timeout support
- Captures stdout and stderr
- Truncates output at 50KB
- Returns exit code

##### `local` - Local File Operations
```rust
pub async fn run_local_search(keyword: &str) -> Result<Value>
pub async fn run_local_read(path: &str) -> Result<Value>
```

**`run_local_search()`:** Searches filesystem using ripgrep (fast) or find (fallback). Returns up to 50 matching files.

**`run_local_read()`:** Reads file content. Returns error for non-existent files.

##### `github` - Repository Operations
```rust
pub async fn run_github_fetch(url: &str) -> Result<serde_json::Value, anyhow::Error>
```

Clones GitHub repository to RAMFS and maps file structure.

**Parameters:**
- `url` - GitHub repository URL (e.g., `https://github.com/user/repo`)

**Note:** Runs in blocking task to avoid blocking async runtime.

##### `huggingface` - HF Model Operations
```rust
pub fn run_hf_download(
    repo: &str,
    include: Option<&str>
) -> Result<serde_json::Value>
```

Lists files from a HuggingFace model repository.

**Parameters:**
- `repo` - Repository ID (e.g., `"meta-llama/Llama-3.1-8B"`)
- `include` - Optional filter pattern (e.g., `".gguf"` to filter GGUF files)

##### `search` - SearXNG Client
```rust
pub async fn query_searxng(
    query: &str,
    limit: usize,
    search_url: &str
) -> Result<Vec<Value>>
```

**Returns:** Array of search results with `title`, `url`, and `snippet` fields.

##### `web` - HTTP Client
```rust
pub async fn fetch_rendered_text_batch(urls: Vec<String>) -> Result<String>
```

Extracts rendered text content from multiple URLs concurrently.

##### `sys` - System Operations
```rust
pub async fn run_sys_snapshot() -> Result<serde_json::Value, anyhow::Error>
pub async fn run_sys_act(
    action: &str,
    x: Option<i32>,
    y: Option<i32>,
    text: Option<&str>,
) -> Result<serde_json::Value, anyhow::Error>
```

**`run_sys_snapshot()`:** Captures OS display as base64-encoded PNG.

**`run_sys_act()`:** Performs desktop automation.
- `action` - `"mouse_move"`, `"click"`, `"right_click"`, `"type"`
- `x`, `y` - Coordinates for mouse actions
- `text` - Text to type

##### `unified_search` - Multi-Backend Search
```rust
pub async fn run_unified_search(
    query: &str,
    depth: &str,
    limit: usize,
    search_url: &str
) -> Result<serde_json::Value, anyhow::Error>
```

Combines multiple search backends with depth-based result limiting.

---

## Error Types

### SovaError Variants

| Variant | When Used | Example Message |
|---------|-----------|-----------------|
| `ConfigError` | Config file issues | "Config error: failed to load" |
| `ToolError` | Tool execution failures | "Tool error in 'vision': timeout" |
| `NetworkError` | HTTP/network failures | "Network error: connection refused" |
| `ValidationError` | Invalid input | "Validation error: invalid port" |
| `SerializationError` | JSON/TOML parse errors | "Serialization error: invalid TOML" |

### Error Handling Pattern

```rust
use sov_cli::error::SovaError;
use anyhow::Result;

async fn example() -> Result<Value> {
    let config = SovaConfig::load()
        .map_err(|e| SovaError::ConfigError(e.to_string()))?;

    let result = run_web_search("test", 10, &config.get_search_url())
        .await
        .map_err(|e| SovaError::NetworkError(e.to_string()))?;

    Ok(result)
}
```

---

## Usage Examples

### Example 1: Loading Configuration

```rust
use sov_cli::config::SovaConfig;

// Load from default path
let config = SovaConfig::load();

// Get values with defaults
let compute_port = config.get_compute_port();  // 8087 if not set
let search_url = config.get_search_url();      // "http://127.0.0.1:8889"

// Update and save
let mut updated = config.clone();
updated.compute_port = Some(9090);
updated.save()?;
```

### Example 2: Using the Runtime Dispatcher

```rust
use sov_cli::runtime::AdvancedDispatcher;
use sov_cli::config::SovaConfig;
use serde_json::json;

let config = SovaConfig::load();
let dispatcher = AdvancedDispatcher::new_default(config);

// Execute a tool
let result = dispatcher
    .execute_tool_with_enforcer(
        "web.search",
        json!({"query": "rust programming", "depth": "balanced"})
    )
    .await?;

println!("{}", result);
```

### Example 3: Custom Permission Policy

```rust
use sov_cli::runtime::{AdvancedDispatcher, PermissionPolicy, EnforcementResult};
use serde_json::Value;

struct DenySysPolicy;

impl PermissionPolicy for DenySysPolicy {
    fn check(&self, tool_name: &str, _params: &Value) -> EnforcementResult {
        if tool_name.starts_with("sys.") {
            EnforcementResult::Denied("System tools are blocked".to_string())
        } else {
            EnforcementResult::Allowed
        }
    }
}

let config = SovaConfig::load();
let dispatcher = AdvancedDispatcher::new(
    Box::new(DenySysPolicy),
    config
);

// sys.act will be denied
let result = dispatcher
    .execute_tool_with_enforcer("sys.act", json!({"action": "click"}))
    .await?;

// Result: {"success":false,"error":"PERMISSION_DENIED (Code 102): System tools are blocked"}
```

### Example 4: Export Tool Schemas

```rust
use sov_cli::runtime::AdvancedDispatcher;

let schemas = AdvancedDispatcher::export_schemas();

// schemas is a JSON array of OpenAI-style function definitions
// Can be used for agent integration
println!("{}", serde_json::to_string_pretty(&schemas)?);
```

### Example 5: Using CLI Response Wrapper

```rust
use sov_cli::schemas::CliResponse;
use serde_json::json;

// Success response
let success = CliResponse::success(json!({
    "results": ["item1", "item2"],
    "count": 2
}));
println!("{}", serde_json::to_string_pretty(&success)?);
// {"success":true,"data":{"results":["item1","item2"],"count":2}}

// Error response
let error: CliResponse<()> = CliResponse::error(
    "Invalid parameter: port must be 1-65535".to_string()
);
println!("{}", serde_json::to_string_pretty(&error)?);
// {"success":false,"error":"Invalid parameter: port must be 1-65535"}
```

---

## Type Signatures for Tool Registration

Tool registration uses OpenAI function-calling schema format:

```json
{
  "type": "function",
  "function": {
    "name": "tool_name",
    "description": "Tool description",
    "parameters": {
      "type": "object",
      "properties": {
        "param1": {"type": "string", "description": "..."}
      },
      "required": ["param1"]
    }
  }
}
```

All tools follow this schema format. See `AdvancedDispatcher::export_schemas()` for complete examples.

---

## Module Re-exports

The `sov_cli` crate re-exports the following at the top level:

```rust
pub mod cmd;        // CLI parsing and dispatch
pub mod config;     // Configuration management
pub mod error;      // Error types
pub mod runtime;    // Tool dispatcher
pub mod schemas;    // Response wrappers
pub mod tools;      // Tool implementations
```

Use `sov_cli::module_name::Type` to access any public API.

---

## Build Information

Version information is embedded at compile time:

```rust
let version = env!("CARGO_PKG_VERSION");           // "2.1.0"
let git_describe = option_env!("VERGEN_GIT_DESCRIBE");  // Git tag/commit
let build_timestamp = option_env!("VERGEN_BUILD_TIMESTAMP");  // Build time
let target_triple = option_env!("VERGEN_CARGO_TARGET_TRIPLE");  // Platform
```

These are available in the `sov-cli version` command output.

---

*This API reference is generated from sov-cli v2.1.0 source code. For the latest updates, run `cargo doc --open` in the sov-cli source directory.*
