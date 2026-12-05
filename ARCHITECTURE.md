# Architecture — sov-cli v2.1.0

This document describes the technical architecture of **Sovereign CLI (sov-cli)**, a universal command-line interface for the Sovereign Matrix agent ecosystem.

## Table of Contents

- [Overview](#overview)
- [Module Structure](#module-structure)
- [Data Flow](#data-flow)
- [Error Handling](#error-handling)
- [Configuration System](#configuration-system)
- [Vision Routing](#vision-routing)
- [Tool Registration](#tool-registration)
- [Runtime Dispatch](#runtime-dispatch)
- [Permission Policy](#permission-policy)

---

## Overview

sov-cli is designed as a modular, extensible CLI tool that provides unified access to various AI/ML services. The architecture follows a layered approach:

```
┌─────────────────────────────────────────────────────────────┐
│                         CLI Layer                           │
│                    (main.rs + cmd/)                         │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    Configuration Layer                      │
│                      (config.rs)                            │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Runtime Layer                          │
│                   (runtime/mod.rs)                          │
│  ┌──────────────────────────────────────────────────────┐  │
│  │           Permission Policy Enforcement               │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                       Tool Layer                            │
│                     (tools/mod.rs)                          │
│  ┌─────┬─────┬──────┬──────┬──────┬──────┬──────┬──────┐  │
│  │ Web │ Git │ Vis. │ Comp │ Shell │ Sys │ HF  │ Local│  │
│  └─────┴─────┴──────┴──────┴──────┴──────┴──────┴──────┘  │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    External Services                        │
│  (SearXNG, Local LLMs, Vision Models, GitHub, HuggingFace) │
└─────────────────────────────────────────────────────────────┘
```

---

## Module Structure

sov-cli consists of **17 modules** organized into logical layers:

### Core Modules (5)

| Module | File | Responsibility |
|--------|------|-----------------|
| **main** | `main.rs` | Entry point, async runtime initialization, output formatting |
| **cmd** | `cmd/mod.rs` | CLI argument parsing (clap), command dispatch |
| **config** | `config.rs` | Configuration loading, TOML parsing, defaults |
| **error** | `error.rs` | Centralized error types (SovaError enum) |
| **schemas** | `schemas/mod.rs` | Response wrappers (CliResponse), serialization |

### Runtime Modules (1)

| Module | File | Responsibility |
|--------|------|-----------------|
| **runtime** | `runtime/mod.rs` | Tool dispatch, permission policy, schema export |

### Tool Modules (11)

| Module | File | Responsibility |
|--------|------|-----------------|
| **tools::compute** | `tools/compute.rs` | LLM inference proxy |
| **tools::vision** | `tools/vision.rs` | Multi-mode vision analysis |
| **tools::search** | `tools/search.rs` | SearXNG web search |
| **tools::web** | `tools/web.rs` | Web scraping, text extraction |
| **tools::unified_search** | `tools/unified_search.rs` | Unified search interface |
| **tools::github** | `tools/github.rs` | Repo cloning, file mapping |
| **tools::huggingface** | `tools/huggingface.rs` | HF model/dataset operations |
| **tools::local** | `tools/local.rs` | Local file operations |
| **tools::shell** | `tools/shell.rs` | Shell command execution |
| **tools::sys** | `tools/sys.rs` | System automation (desktop) |
| **tools::mod** | `tools/mod.rs` | Tool registration, exports |

---

## Data Flow

The execution flow follows a clear path from CLI invocation to final output:

```
┌──────────────┐
│ CLI Command  │
│   (user)     │
└──────┬───────┘
       │
       ▼
┌─────────────────────────────────────┐
│  1. main.rs parses CLI args         │
│     - clap::Parser                  │
│     - Loads config                  │
│     - Sets output mode              │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│  2. cmd::dispatch() routes to       │
│     appropriate command handler     │
│     - Maps Commands enum to handler │
│     - Validates parameters          │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│  3. Handler calls tool function     │
│     - tools::*::*()                 │
│     - Passes config + params        │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│  4. Tool executes operation         │
│     - HTTP requests (reqwest)       │
│     - File I/O                      │
│     - System calls                  │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│  5. Result formatted as JSON        │
│     - serde_json::Value             │
│     - CliResponse wrapper (if --json)│
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│  6. Output written to stdout        │
│     - Pretty JSON (default)         │
│     - Plain text (--output plain)   │
└─────────────────────────────────────┘
```

### Example Flow: `sov-cli search "rust" --depth deep`

1. **CLI Parsing**: `cmd::Opts` parsed via clap, `Commands::Search` extracted
2. **Dispatch**: `cmd::dispatch()` matches `Search` command
3. **Tool Call**: `tools::run_web_search("rust", 30, config_url)` invoked
4. **HTTP Request**: `reqwest::Client` queries SearXNG instance
5. **Response Processing**: Results parsed to JSON
6. **Output**: Formatted JSON printed to stdout

---

## Error Handling

sov-cli uses a centralized error system with the **SovaError** enum:

```rust
pub enum SovaError {
    ConfigError(String),      // Configuration loading/parsing failures
    ToolError {               // Tool execution failures
        tool: String,
        message: String,
    },
    NetworkError(String),     // HTTP/network failures
    ValidationError(String),  // Input validation failures
    SerializationError(String), // JSON/TOML serialization failures
}
```

### Error Flow

```
Tool Failure
      │
      ▼
SovaError::ToolError { tool: "vision", message: "..." }
      │
      ▼
Converted to anyhow::Error (via ? operator)
      │
      ▼
Handled in main.rs match block
      │
      ▼
Formatted as CliResponse::error() or plain text
      │
      ▼
Written to stderr, exit code 1
```

### Error Display

- **JSON mode** (`--json`): Wrapped in `CliResponse` with error field
- **Plain mode** (`--output plain`): Direct error message to stderr
- **Default mode**: Error message + help hint (unless `--quiet`)

---

## Configuration System

Configuration uses a **dual-layer approach**:

### 1. Config File: `~/.sov-cli.toml`

```toml
[targets]
local = "127.0.0.1"
server = "127.0.0.1"

search_url = "http://127.0.0.1:8889"
compute_port = 8087
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8088
request_timeout = 30
```

### 2. CLI Flags Override

```bash
sov-cli compute "test" --config /custom/path/config.toml --port 9999 --timeout 60
```

**Priority**: CLI flags > Config file > Defaults

### Config Loading Flow

```
1. Check --config flag
   ├─ Yes → Load from custom path
   └─ No  → Use default (~/.sov-cli.toml)
2. Parse TOML (or use defaults if missing/invalid)
3. Override with CLI flags (--port, --timeout, etc.)
4. Return SovaConfig instance
```

---

## Vision Routing

Vision requests are routed to **three specialized backends** based on mode:

```
                    Vision Request
                          │
                          ▼
                 ┌────────────────┐
                 │  Mode Parameter │
                 │  (see/ocr/agent)│
                 └────────┬───────┘
                          │
         ┌────────────────┼────────────────┐
         │                │                │
         ▼                ▼                ▼
   ┌──────────┐     ┌──────────┐     ┌──────────┐
   │   see    │     │   ocr    │     │  agent   │
   │  :8086   │     │  :8086   │     │  :8088   │
   │ General  │     │  Text    │     │   GUI    │
   │ Analysis │     │Extract.  │     │  Ops.    │
   └──────────┘     └──────────┘     └──────────┘
```

### Backend Configuration

| Mode | Port | Default Model | Purpose |
|------|------|---------------|---------|
| **see** | 8086 | Qwen3.5-2B-Q8_0.gguf | General image description |
| **ocr** | 8086 | Qwen3.5-2B-Q8_0.gguf | Text extraction |
| **agent** | 8088 | UI-TARS-2B-SFT-Q8_0.gguf | GUI automation |

### Auto-Detection

Vision backends automatically detect model names via `/v1/models` endpoint:

```rust
// tools/vision.rs
async fn detect_vision_model(client: &Client, base_url: &str) -> Option<String> {
    let url = format!("{}/v1/models", base_url);
    let resp = client.get(&url).timeout(Duration::from_secs(5)).send().await.ok()?;
    let json: Value = resp.json().await.ok()?;
    json["data"].as_array()?.first()?["id"].as_str().map(String::from)
}
```

---

## Tool Registration

Tools are registered in the runtime dispatcher for schema export:

```rust
// runtime/mod.rs
impl AdvancedDispatcher {
    pub fn export_tool_schemas(&self) -> Value {
        json!([
            // web.search
            {
                "type": "function",
                "function": {
                    "name": "web.search",
                    "description": "Search the web via SearXNG",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "query": {"type": "string"},
                            "limit": {"type": "integer"}
                        }
                    }
                }
            },
            // ... other tools
        ])
    }
}
```

### Available Tools

| Tool Name | Description | Parameters |
|-----------|-------------|------------|
| `web.search` | Web search via SearXNG | query, limit |
| `web.extract` | Extract text from URL | urls[] |
| `github.fetch` | Clone and map GitHub repo | url |
| `sys.snapshot` | Capture system state | - |
| `sys.act` | Perform system action | action, x, y, text |
| `compute` | LLM inference | prompt, stream |
| `vision` | Image analysis | image, prompt, mode |
| `hf` | HuggingFace operations | repo, include |

---

## Runtime Dispatch

The runtime dispatcher handles tool execution with permission enforcement:

```rust
impl AdvancedDispatcher {
    pub async fn dispatch(&self, tool_name: &str, params: Value) -> Result<Value, SovaError> {
        // 1. Check permission
        match self.policy.check(tool_name, &params) {
            EnforcementResult::Allowed => {},
            EnforcementResult::Denied(reason) => {
                return Err(SovaError::ToolError {
                    tool: tool_name.into(),
                    message: reason,
                });
            }
        }

        // 2. Route to appropriate tool handler
        match tool_name {
            "web.search" => run_web_search(...).await,
            "github.fetch" => run_github_fetch(...).await,
            // ... other tools
            _ => Err(SovaError::ToolError {
                tool: tool_name.into(),
                message: "Unknown tool".into(),
            }),
        }
    }
}
```

### Dispatch Flow

```
Tool Request (name + params)
        │
        ▼
┌───────────────────────┐
│ Permission Policy     │
│ Check                 │
└───────┬───────┬───────┘
        │       │
    Allow│    Deny
        │       │
        ▼       ▼
   ┌──────┐  ┌─────────┐
   │ Tool │  │ Error   │
   │Exec. │  │ Return  │
   └──┬───┘  └─────────┘
      │
      ▼
   Result
```

---

## Permission Policy

sov-cli implements a **permission policy system** inspired by security best practices:

### Policy Trait

```rust
pub trait PermissionPolicy {
    fn check(&self, tool_name: &str, params: &Value) -> EnforcementResult;
}

pub enum EnforcementResult {
    Allowed,
    Denied(String),
}
```

### Default Policy: `DefaultSovereignPolicy`

The default policy permits all tools, relying on RAMFS isolation for security:

```rust
pub struct DefaultSovereignPolicy;

impl PermissionPolicy for DefaultSovereignPolicy {
    fn check(&self, _tool_name: &str, _params: &Value) -> EnforcementResult {
        // All tools permitted - RAMFS provides isolation
        EnforcementResult::Allowed
    }
}
```

### Custom Policy Example

A restrictive policy could be implemented:

```rust
pub struct RestrictivePolicy {
    allowed_tools: HashSet<String>,
}

impl PermissionPolicy for RestrictivePolicy {
    fn check(&self, tool_name: &str, _params: &Value) -> EnforcementResult {
        if self.allowed_tools.contains(tool_name) {
            EnforcementResult::Allowed
        } else {
            EnforcementResult::Denied(format!("Tool '{}' not allowed", tool_name))
        }
    }
}
```

---

## Output Modes

sov-cli supports three output modes:

### 1. Default JSON Output (default)

```json
{
  "data": {
    "results": [...]
  }
}
```

### 2. JSON Wrapper Mode (`--json`)

```json
{
  "success": true,
  "data": {
    "results": [...]
  }
}
```

### 3. Plain Text Mode (`--output plain`)

```
[Raw data content without JSON formatting]
```

---

## Concurrency Model

- **Async Runtime**: tokio (async/await)
- **Blocking Operations**: Spawned via `tokio::task::spawn_blocking`
  - GitHub cloning (git operations)
  - File I/O in tight loops

```rust
// Example: GitHub fetch
pub async fn run_github_fetch(url: &str) -> Result<Value, anyhow::Error> {
    let url = url.to_string();
    let result = tokio::task::spawn_blocking(move || {
        github::clone_and_map_repo(&url)
    }).await??;
    Ok(serde_json::json!(result))
}
```

---

## Dependencies

### Core Dependencies

- **clap** (4.x): CLI argument parsing
- **tokio** (1.x): Async runtime
- **serde** / **serde_json**: Serialization
- **anyhow**: Error handling
- **thiserror**: Error derive macros
- **reqwest**: HTTP client
- **toml**: Config parsing

### Feature Flags

- **desktop**: Enables system automation (requires `libxdo-dev`)

---

## Testing Strategy

- **Unit Tests**: Module-level tests (`#[cfg(test)]`)
- **Integration Tests**: Command-level tests
- **Test Count**: 241 tests (as of v2.1.0)

### Running Tests

```bash
# All tests
cargo test

# Unit tests only
cargo test --lib

# Integration tests only
cargo test --test '*'

# With output
cargo test -- --nocapture
```

---

## Build & Release

### Release Profile Optimizations

```toml
[profile.release]
opt-level = 3        # Maximum optimization
lto = true           # Link-time optimization
codegen-units = 1    # Single codegen unit for better optimization
strip = true         # Strip symbols from binary
```

### Build Commands

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Install locally
cargo install --path .

# Cross-compile
cargo build --release --target aarch64-unknown-linux-gnu
```

---

## ASCII Architecture Diagram

```
                    ┌─────────────────────┐
                    │     CLI Invocation  │
                    │   $ sov-cli <cmd>   │
                    └──────────┬──────────┘
                               │
                    ┌──────────▼──────────┐
                    │    main.rs          │
                    │  - Parse CLI args   │
                    │  - Load config      │
                    │  - Set output mode  │
                    └──────────┬──────────┘
                               │
                    ┌──────────▼──────────┐
                    │   cmd::dispatch()   │
                    │  Route to handler   │
                    └──────────┬──────────┘
                               │
         ┌─────────────────────┼─────────────────────┐
         │                     │                     │
         ▼                     ▼                     ▼
   ┌──────────┐         ┌──────────┐         ┌──────────┐
   │  search  │         │ compute  │         │  vision  │
   │ handler  │         │ handler  │         │ handler  │
   └─────┬────┘         └─────┬────┘         └─────┬────┘
         │                     │                     │
         └─────────────────────┼─────────────────────┘
                               │
                    ┌──────────▼──────────┐
                    │  Tool Layer         │
                    │  - web.*            │
                    │  - github.*         │
                    │  - compute.*        │
                    │  - vision.*         │
                    │  - sys.*            │
                    └──────────┬──────────┘
                               │
                    ┌──────────▼──────────┐
                    │  External Services  │
                    │  - SearXNG          │
                    │  - Local LLMs       │
                    │  - Vision Models    │
                    │  - GitHub API       │
                    │  - HuggingFace API  │
                    └─────────────────────┘
```

---

## Extension Points

### Adding a New Tool

1. Create module in `tools/` directory
2. Implement tool function with signature:
   ```rust
   pub async fn run_my_tool(params: ...) -> Result<Value, anyhow::Error>
   ```
3. Add to `tools/mod.rs` exports
4. Register in `cmd/mod.rs` command enum
5. Add handler in `cmd::dispatch()`
6. Add schema in `runtime/mod.rs`

### Adding a New Command

1. Add variant to `Commands` enum in `cmd/mod.rs`
2. Add match arm in `cmd::dispatch()`
3. Implement command handler logic

---

## Performance Considerations

- **Startup Time**: Minimal (no heavy initialization)
- **Memory Usage**: Low (streaming where possible)
- **Network**: Timeout defaults (30s), configurable
- **Concurrency**: Non-blocking I/O via tokio

---

## Security Model

- **Isolation**: Designed for RAMFS isolation environments
- **Permissions**: Policy-based access control
- **Network**: All HTTP requests use configured endpoints
- **Files**: Respect user permissions, no privilege escalation

---

## Version Information

- **Current Version**: v2.1.0
- **Rust Version**: 1.70+
- **Target Triple**: Detected via vergen
- **Build Timestamp**: Embedded in version output

```bash
$ sov-cli version
sov-cli 2.1.0 (target x86_64-unknown-linux-gnu, rustc 1.70.0, built 2025-04-23)
```

---

## See Also

- [README.md](README.md) — User documentation
- [QUICKSTART.md](QUICKSTART.md) — Getting started guide
- [CHANGELOG.md](CHANGELOG.md) — Version history
- [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) — Release process

---

*Document version: 1.0*
*Last updated: 2025-04-23*
*Maintainer: Sovereign Matrix Project*
