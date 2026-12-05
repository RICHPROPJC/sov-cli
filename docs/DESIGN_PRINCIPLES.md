# Design Principles — sov-cli v2.1.0

This document describes the core design philosophy, architectural decisions, and principles that guide the development of **Sovereign CLI (sov-cli)**. Understanding these principles helps contributors make consistent decisions and maintain the project's vision.

## Table of Contents

- [Core Design Principles](#core-design-principles)
- [Architecture Decisions](#architecture-decisions)
- [Trade-offs and Rationale](#trade-offs-and-rationale)
- [Anti-patterns to Avoid](#anti-patterns-to-avoid)
- [Extension Points and Plugin Philosophy](#extension-points-and-plugin-philosophy)
- [Error Handling Philosophy](#error-handling-philosophy)
- [Configuration Philosophy](#configuration-philosophy)
- [Versioning and Backward Compatibility](#versioning-and-backward-compatibility)

---

## Core Design Principles

### 1. Simplicity

**Principle**: Keep the tool simple, predictable, and easy to understand.

sov-cli prioritizes simplicity over cleverness:

- **Single Purpose**: Each tool has a clear, well-defined purpose (e.g., `web.search` searches, `github.fetch` clones)
- **Minimal Dependencies**: We use only necessary dependencies. The core CLI depends on ~15 crates, keeping the binary small (~5.6MB)
- **Clear APIs**: Tool functions follow consistent patterns: `async fn run_<tool>(params) -> Result<Value, anyhow::Error>`
- **Predictable Behavior**: Commands behave consistently across platforms and use cases

```rust
// Simple, predictable tool signature
pub async fn run_web_search(
    query: &str,
    limit: usize,
    search_url: &str,
) -> Result<serde_json::Value, anyhow::Error>
```

**Rationale**: Simplicity reduces cognitive load, makes onboarding easier, and reduces bugs. Complex systems should emerge from simple, well-composed parts.

### 2. Composability

**Principle**: Build small, focused tools that can be combined to solve complex problems.

sov-cli is designed as a **toolkit** of composable primitives:

- **Modular Tools**: Each tool (search, compute, vision, github, etc.) operates independently
- **Unified Output**: All tools return structured JSON, enabling easy composition via shell pipes or scripts
- **No Lock-in**: Tools can be used standalone or combined in workflows
- **Schema-based**: Tools export OpenAI-style function schemas for agent integration

```bash
# Example: Compose tools via shell pipeline
sov-cli search "rust async" | jq '.[].url' | xargs sov-cli read
```

**Rationale**: Composable tools are more flexible than monolithic applications. Users can build custom workflows by combining primitives.

### 3. Explicitness

**Principle**: Make behavior explicit, avoid magic behavior, and fail fast.

sov-cli favors explicit configuration and behavior:

- **Explicit Configuration**: Settings are in `~/.sov-cli.toml`, not hidden in code
- **Clear Error Messages**: Errors include tool name, context, and actionable guidance
- **No Hidden State**: Tools don't maintain hidden state between calls
- **Typed Errors**: `SovaError` enum makes error types explicit and testable

```rust
// Explicit error type with context
pub enum SovaError {
    #[error("Tool error in '{tool}': {message}")]
    ToolError { tool: String, message: String },
    // ... other variants
}
```

**Rationale**: Explicitness reduces surprises, makes debugging easier, and improves maintainability. Magic behavior is a source of bugs.

### 4. Performance

**Principle**: Optimize for the common case, but avoid premature optimization.

sov-cli balances performance with simplicity:

- **Async I/O**: All network operations use Tokio for non-blocking I/O
- **Release Builds**: LTO + strip produce small, fast binaries
- **Sensible Defaults**: 30s timeout, concurrent URL fetching, efficient JSON serialization
- **No Unnecessary Abstractions**: Direct HTTP calls, minimal indirection

```toml
[profile.release]
opt-level = 3        # Maximum optimization
lto = true           # Link-time optimization
codegen-units = 1    # Better optimization at cost of compile time
strip = true         # Smaller binary
```

**Trade-off**: We optimize for user-facing performance (startup, response time) over compile time. Release builds take longer but produce better binaries.

**Rationale**: CLI tools are latency-sensitive. Users expect instant feedback. Optimization focuses on hot paths, not micro-optimizations.

---

## Architecture Decisions

### Decision 1: Why Rust?

**Choice**: Rust as the implementation language.

**Rationale**:
- **Memory Safety**: No segfaults, buffer overflows, or data races
- **Zero-Cost Abstractions**: High-level code with low-level performance
- **Cross-Platform**: Single codebase compiles to Linux, macOS, Windows, ARM64
- **Strong Type System**: Catches errors at compile time, not runtime
- **Modern Tooling**: Cargo, rustfmt, clippy improve developer experience

**Trade-offs**: Rust has a steep learning curve and longer compile times than Go/Python. However, the gains in safety, performance, and maintainability justify the cost.

### Decision 2: Why Async (Tokio)?

**Choice**: Async/await with Tokio runtime instead of threads or sync I/O.

**Rationale**:
- **Network-Bound Workload**: Most operations (HTTP requests, API calls) are I/O bound
- **Concurrency**: Async allows concurrent requests without thread overhead
- **Scalability**: Thousands of concurrent connections with minimal memory
- **Ecosystem**: Tokio is the de facto standard for async Rust

```rust
// Concurrent URL fetching without thread overhead
pub async fn fetch_rendered_text_batch(urls: Vec<String>) -> Result<String> {
    let client = Client::new();
    let futures: Vec<_> = urls.into_iter()
        .map(|url| client.get(&url).send())
        .collect();
    let results = futures::future::join_all(futures).await;
    // ...
}
```

**Trade-offs**: Async adds complexity (color functions, cancel safety). We mitigate this by keeping async boundaries shallow and using `spawn_blocking` for CPU-bound work.

### Decision 3: Why JSON Output?

**Choice**: All tools return structured JSON by default.

**Rationale**:
- **Machine-Readable**: Easy to parse with jq, scripts, or other tools
- **Language-Agnostic**: JSON parsers exist in every language
- **Agent Integration**: LLM agents can easily parse and use JSON responses
- **Extensible**: JSON schema can evolve without breaking consumers

**Trade-offs**: JSON is verbose for human consumption. We address this with `--output plain` flag for human-readable output.

### Decision 4: Why Permission Policy System?

**Choice**: Trait-based `PermissionPolicy` for access control.

**Rationale**:
- **Flexibility**: Users can implement custom policies without modifying core
- **Security**: Fine-grained control over what tools can do
- **Testability**: Policies can be unit tested independently
- **RAMFS Isolation**: Default policy permits all tools, relying on RAMFS for security

```rust
pub trait PermissionPolicy {
    fn check(&self, tool_name: &str, params: &Value) -> EnforcementResult;
}

// Users can implement custom policies
pub struct RestrictivePolicy {
    allowed_tools: HashSet<String>,
}
```

**Trade-offs**: Policy system adds indirection. However, the flexibility justifies the cost for security-sensitive deployments.

### Decision 5: Why TOML Configuration?

**Choice**: TOML for configuration files instead of JSON, YAML, or INI.

**Rationale**:
- **Human-Readable**: Clean syntax, easy to edit by hand
- **Type-Safe**: Preserves types (integers, booleans, arrays)
- **Comments**: Supports comments for documentation
- **Rust Ecosystem**: First-class support via `toml` crate

```toml
# Clear, commented configuration
search_url = "http://127.0.0.1:8889"
vision_see_port = 8086  # General image understanding
request_timeout = 30     # seconds
```

**Trade-offs**: TOML is less expressive than YAML for complex configs. sov-cli's flat config structure avoids this issue.

---

## Trade-offs and Rationale

### Trade-off 1: Binary Size vs. Features

**Decision**: Prioritize features over minimal binary size.

- **Current**: ~5.6MB stripped binary with all features
- **Alternative**: Could use `#![no_std]` or dynamic linking for smaller size

**Rationale**: Storage is cheap; developer time is expensive. The binary size is acceptable for a modern CLI tool. Users benefit from features like JSON parsing, HTTP client, and async runtime.

### Trade-off 2: Compile Time vs. Runtime Performance

**Decision**: Optimize for runtime performance at the cost of compile time.

- **Release Profile**: `lto = true`, `codegen-units = 1` (slow compile, fast binary)
- **Dependencies**: Use feature-rich crates (reqwest, serde) vs. minimal alternatives

**Rationale**: CLI tools are compiled once but run many times. Users care about execution speed, not how long `cargo build` takes.

### Trade-off 3: Flexibility vs. Simplicity

**Decision**: Provide sensible defaults but allow override via CLI flags.

- **Defaults**: Config file with reasonable values (30s timeout, port 8087)
- **Overrides**: `--port`, `--timeout`, `--config` flags for ad-hoc changes

**Rationale**: Defaults make the tool easy to use. Overrides provide flexibility without configuration complexity.

### Trade-off 4: Local-First vs. Cloud Services

**Decision**: Focus on local services (local LLMs, SearXNG) vs. cloud APIs.

- **Local-First**: Assumes local models, search instances
- **No Cloud Lock-In**: No hardcoded OpenAI, Anthropic, or other cloud APIs

**Rationale**: Sovereignty and privacy. Users control their data and compute. Cloud services can be added via custom tools if needed.

---

## Anti-patterns to Avoid

### 1. Don't Add Unnecessary Abstractions

**Bad**: Generic trait for every tool
```rust
// Over-engineered
trait Tool {
    fn execute(&self) -> Result<Value>;
    fn schema(&self) -> Value;
    fn validate(&self, params: &Value) -> Result<()>;
}
```

**Good**: Simple async functions
```rust
// Simple and clear
pub async fn run_web_search(
    query: &str,
    limit: usize,
    search_url: &str,
) -> Result<serde_json::Value, anyhow::Error>
```

**Rationale**: Abstractions add indirection without benefit. YAGNI (You Aren't Gonna Need It).

### 2. Don't Hide Errors

**Bad**: Silent failures or generic errors
```rust
// Hides error context
let result = fetch_url(url).unwrap_or_default();
```

**Good**: Explicit error handling with context
```rust
// Provides context
let result = fetch_url(url)
    .map_err(|e| SovaError::NetworkError(format!("Failed to fetch {}: {}", url, e)))?;
```

**Rationale**: Errors should provide actionable information. Silent failures cause confusion and bugs.

### 3. Don't Break Backward Compatibility

**Bad**: Removing or changing existing behavior
```rust
// Breaking change
pub async fn run_web_search(query: &str, limit: usize) -> Result<Value>
// Old code with `search_url` parameter breaks
```

**Good**: Add new parameters with defaults
```rust
// Non-breaking: new parameter has default
pub async fn run_web_search(
    query: &str,
    limit: usize,
    search_url: Option<&str>,  // New, optional
) -> Result<Value>
```

**Rationale**: Users depend on stable APIs. Breaking changes cause friction. Use semantic versioning to communicate changes.

### 4. Don't Over-Optimize

**Bad**: Premature optimization
```rust
// Micro-optimization with negligible benefit
let results = urls.iter()
    .map(|url| fetch_url(url))
    .collect::<Vec<_>>();  // Pre-allocate for "performance"
```

**Good**: Simple, readable code
```rust
// Clear and idiomatic
let results: Vec<_> = urls.iter()
    .map(|url| fetch_url(url))
    .collect();
```

**Rationale**: "Premature optimization is the root of all evil." Profile first, optimize hot paths only.

### 5. Don't Repeat Yourself (DRY)

**Bad**: Duplicated logic
```rust
// Repeated in multiple tools
let client = reqwest::Client::builder()
    .timeout(Duration::from_secs(30))
    .build()
    .unwrap();
```

**Good**: Shared helper function
```rust
// Single source of truth
fn build_client(timeout_secs: u64) -> Result<Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| SovaError::NetworkError(e.to_string()))
}
```

**Rationale**: Duplication leads to inconsistencies. Fix bugs once, not in multiple places.

---

## Extension Points and Plugin Philosophy

### Tool Registration Pattern

**Philosophy**: Tools are simple async functions, not complex trait objects.

**Adding a New Tool**:
1. Implement `async fn run_my_tool(...)` in `tools/my_tool.rs`
2. Add to `tools/mod.rs` exports
3. Register in `runtime/mod.rs` schema export
4. Add CLI command in `cmd/mod.rs`

```rust
// Step 1: Implement tool function
// tools/my_tool.rs
pub async fn run_my_tool(input: &str) -> Result<Value, anyhow::Error> {
    Ok(json!({"result": input.to_uppercase()}))
}

// Step 2: Export
// tools/mod.rs
pub mod my_tool;

// Step 3: Add schema
// runtime/mod.rs
{
    "type": "function",
    "function": {
        "name": "my_tool",
        "description": "Does something useful",
        "parameters": {
            "type": "object",
            "properties": {
                "input": {"type": "string"}
            },
            "required": ["input"]
        }
    }
}
```

### Custom Permission Policies

**Philosophy**: Users control access via pluggable policies.

**Implementing a Custom Policy**:
```rust
pub struct DenyNetworkPolicy;

impl PermissionPolicy for DenyNetworkPolicy {
    fn check(&self, tool_name: &str, _params: &Value) -> EnforcementResult {
        match tool_name {
            "web.search" | "web.extract" => {
                EnforcementResult::Denied("Network access denied".to_string())
            }
            _ => EnforcementResult::Allowed,
        }
    }
}

// Usage
let dispatcher = AdvancedDispatcher::new(
    Box::new(DenyNetworkPolicy),
    config,
);
```

### Future: WASM Plugin System

**Vision**: WebAssembly-based plugin sandbox for user-contributed tools.

**Design Goals**:
- **Safety**: Plugins run in WASM sandbox (no direct system access)
- **Portability**: WASM binaries work across platforms
- **Performance**: Near-native execution speed
- **Language Agnostic**: Plugins written in Rust, Go, C++, etc.

**Status**: Planned for v3.0.0. Current tool registration mechanism is the precursor.

---

## Error Handling Philosophy

### Error Type Hierarchy

**Philosophy**: Typed errors with context, not string errors.

```rust
pub enum SovaError {
    #[error("Config error: {0}")]
    ConfigError(String),           // Configuration issues

    #[error("Tool error in '{tool}': {message}")]
    ToolError {                    // Tool execution failures
        tool: String,
        message: String,
    },

    #[error("Network error: {0}")]
    NetworkError(String),          // HTTP/connection issues

    #[error("Validation error: {0}")]
    ValidationError(String),       // Input validation

    #[error("Serialization error: {0}")]
    SerializationError(String),    // JSON/TOML parsing
}
```

### Error Handling Patterns

**1. Provide Context**: Use `map_err()` to add context
```rust
let response = client.get(&url).send().await
    .map_err(|e| SovaError::NetworkError(format!("GET {} failed: {}", url, e)))?;
```

**2. Fail Fast**: Validate inputs early
```rust
pub async fn run_web_search(query: &str, limit: usize, _search_url: &str) -> Result<Value, anyhow::Error> {
    if query.is_empty() {
        return Err(SovaError::ValidationError("Query cannot be empty".to_string()).into());
    }
    if limit > 100 {
        return Err(SovaError::ValidationError("Limit cannot exceed 100".to_string()).into());
    }
    // ...
}
```

**3. Don't Suppress Errors**: Avoid `unwrap()`, `expect()` in production code
```rust
// Bad
let config = load_config().unwrap();

// Good
let config = load_config()
    .map_err(|e| SovaError::ConfigError(format!("Failed to load config: {}", e)))?;
```

### Error Display Strategy

- **JSON Mode**: Structured error responses
  ```json
  {
    "status": "error",
    "error": {
      "type": "NetworkError",
      "message": "Connection refused",
      "tool": "search"
    }
  }
  ```

- **Plain Mode**: Human-readable errors to stderr
  ```
  Error: Network error: Connection refused (tool: search)
  Run with --verbose for more details
  ```

---

## Configuration Philosophy

### Configuration Precedence

**Principle**: Explicit override > Config file > Defaults

```
CLI Flags (--port 9999)  →  Highest priority
    ↓
Config File (~/.sov-cli.toml)  →  Medium priority
    ↓
Code Defaults (port 8087)  →  Lowest priority
```

**Rationale**: Users expect CLI flags to work immediately without editing config. Config file persists preferences. Defaults ensure tool works out-of-box.

### Minimal Configuration

**Philosophy**: Provide sensible defaults, require minimal configuration.

**Default Behavior**:
- No config file required
- Assumes local services on standard ports
- 30s timeout for network operations
- JSON output format

**When to Configure**:
- Non-standard service ports
- Different search endpoints
- Custom timeout values
- Alternative config file location

### Configuration Validation

**Principle**: Validate early, fail with clear messages.

```rust
// Validate config values
pub fn validate(&self) -> Result<(), SovaError> {
    if let Some(port) = self.compute_port {
        if !(1..=65535).contains(&port) {
            return Err(SovaError::ValidationError(
                format!("compute_port {} out of range (1-65535)", port)
            ));
        }
    }
    Ok(())
}
```

---

## Versioning and Backward Compatibility

### Semantic Versioning

**Policy**: Follow Semantic Versioning 2.0.0.

- **Major (X.0.0)**: Breaking changes
- **Minor (x.X.0)**: New features, backward compatible
- **Patch (x.x.X)**: Bug fixes, backward compatible

**Example**: `2.1.0`
- Major: 2 (stable API)
- Minor: 1 (vision backends, config validation)
- Patch: 0 (initial release)

### Backward Compatibility Guarantees

**We Promise**:
1. **CLI Flags**: Existing flags will not change behavior
2. **Config Format**: Old config files will continue to work
3. **JSON Output**: Output schemas will be additive (new fields only)
4. **Tool Schemas**: Tool parameters will only grow, not change

**Migration Path**:
- Breaking changes documented in `MIGRATION_GUIDE.md`
- Deprecated features warnings for one minor version
- Clear communication in CHANGELOG.md

### Deprecation Process

**For Breaking Changes**:
1. **Announce**: Document in `ROADMAP.md` and issues
2. **Deprecate**: Add warning for one minor version
3. **Remove**: Remove in next major version
4. **Migrate**: Provide migration guide

**Example**:
```rust
// v2.1.0: Deprecate old parameter
#[deprecated(since = "2.1.0", note = "Use 'depth' parameter instead")]
pub async fn run_web_search_legacy(query: &str, limit: usize) -> Result<Value> {
    // Emit deprecation warning
    eprintln!("Warning: 'limit' parameter is deprecated, use 'depth' instead");
    run_web_search(query, limit).await
}

// v3.0.0: Remove deprecated function
// pub async fn run_web_search_legacy(...) // Removed
```

---

## Design Philosophy Summary

| Principle | Description | Example |
|-----------|-------------|---------|
| **Simplicity** | Clear, single-purpose tools | `web.search` searches, doesn't also fetch |
| **Composability** | Small tools combine to solve big problems | Pipe search results to `read` command |
| **Explicitness** | No magic, fail fast with context | Typed errors, clear error messages |
| **Performance** | Optimize for user experience, not compile time | Async I/O, release profile optimizations |
| **Sovereignty** | Local-first, user-controlled data | No cloud API lock-in, local models |
| **Extensibility** | Easy to add tools, customize behavior | Permission policies, tool registration |
| **Reliability** | Stable APIs, backward compatibility | Semantic versioning, migration guides |

---

## Contributing with Design Principles

When contributing to sov-cli, ask yourself:

1. **Simplicity**: Is this the simplest solution that works?
2. **Composability**: Can this be combined with other tools?
3. **Explicitness**: Is behavior obvious, or are there hidden assumptions?
4. **Performance**: Does this improve user-facing performance?
5. **Compatibility**: Does this break existing behavior? If so, is it worth it?

**Code Review Criteria**:
- Does it follow existing patterns?
- Is error handling explicit and context-rich?
- Is it backward compatible?
- Does it add unnecessary complexity?
- Are tests included?

---

## Further Reading

- [ARCHITECTURE.md](ARCHITECTURE.md) — Technical architecture and module structure
- [API_REFERENCE.md](API_REFERENCE.md) — Public API documentation
- [CONTRIBUTING_GUIDE.md](CONTRIBUTING_GUIDE.md) — Development workflow
- [ROADMAP.md](ROADMAP.md) — Future plans and design evolution

---

*Document version: 1.0*
*Last updated: 2026-04-23*
*Maintainer: Sovereign Matrix Project*
