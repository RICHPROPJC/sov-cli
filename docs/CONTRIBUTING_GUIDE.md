# Contributor Guide — sov-cli v2.1.0

This is the **detailed contributor guide** for Sovereign CLI (sov-cli). It expands on the basic [CONTRIBUTING.md](../CONTRIBUTING.md) with in-depth information about the codebase, development workflows, and best practices.

## Table of Contents

- [1. Development Environment Setup](#1-development-environment-setup)
- [2. Code Organization Walkthrough](#2-code-organization-walkthrough)
- [3. Adding a New Tool](#3-adding-a-new-tool)
- [4. Running Tests Locally](#4-running-tests-locally)
- [5. Code Review Process](#5-code-review-process)
- [6. Release Process](#6-release-process)
- [7. Troubleshooting Common Issues](#7-troubleshooting-common-issues)

---

## 1. Development Environment Setup

### 1.1 Prerequisites

Before you start contributing, ensure your development environment meets these requirements:

**Required:**
- **Rust toolchain** 1.70 or later
  ```bash
  rustc --version  # Should be 1.70+
  cargo --version
  ```

**Optional (for feature testing):**
- **Local LLM endpoint** on port 8087 (for `compute` tool)
- **Vision models** on ports 8086 (see/ocr) and 8088 (agent)
- **SearXNG** instance on port 8889 (for `search` tool)
- **Desktop libraries** `libxdo-dev` (for `sys` tool on Linux)

### 1.2 Fork and Clone

1. Fork the repository on GitHub
2. Clone your fork locally:
   ```bash
   git clone https://github.com/YOUR_USERNAME/sov-cli.git
   cd sov-cli
   ```

3. Add the upstream remote:
   ```bash
   git remote add upstream https://github.com/sov-matrix/sov-cli.git
   ```

### 1.3 Initial Build

1. Fetch dependencies:
   ```bash
   cargo fetch
   ```

2. Run initial checks:
   ```bash
   cargo check          # Verify compilation
   cargo test           # Run test suite (241 tests)
   cargo fmt --check    # Verify formatting
   cargo clippy -- -D warnings  # Run linter
   ```

3. Build the debug binary:
   ```bash
   cargo build
   ```

4. Test your build:
   ```bash
   ./target/debug/sov-cli --help
   ./target/debug/sov-cli version
   ```

### 1.4 Development Tools

We recommend installing these helpful tools:

```bash
# Install development tools
cargo install cargo-watch      # Watch for changes and rebuild
cargo install cargo-edit       # Manage dependencies from CLI
cargo install cargo-audit      # Security audit

# Optional: Install pre-commit hooks (if .pre-commit-config.yaml exists)
pip install pre-commit
pre-commit install
```

---

## 2. Code Organization Walkthrough

### 2.1 Module Overview

sov-cli is organized into **17 modules** across three layers:

```
src/
├── main.rs              # Entry point (1)
├── config.rs            # Configuration management (1)
├── error.rs             # Error types (1)
├── cmd/
│   └── mod.rs          # CLI commands & dispatch (1)
├── schemas/
│   └── mod.rs          # Response wrappers (1)
├── runtime/
│   └── mod.rs          # Tool dispatcher + permissions (1)
└── tools/              # Tool implementations (11)
    ├── mod.rs          # Tool exports
    ├── compute.rs      # LLM inference
    ├── vision.rs       # Image analysis (3 modes)
    ├── search.rs       # Web search via SearXNG
    ├── unified_search.rs
    ├── web.rs          # Web scraping
    ├── github.rs       # GitHub repo operations
    ├── huggingface.rs  # HF model operations
    ├── local.rs        # Local file operations
    ├── shell.rs        # Shell command execution
    └── sys.rs          # System automation
```

### 2.2 Data Flow

Understanding the request flow is critical for contributing:

```
User Command
    │
    ▼
main.rs
    │ → Parses CLI args (clap)
    │ → Loads config (~/.sov-cli.toml)
    │ → Sets output mode (--json, --output plain)
    │
    ▼
cmd::dispatch()
    │ → Matches Commands enum variant
    │ → Validates parameters
    │
    ▼
Tool Handler
    │ → Calls tools::* function
    │ → Passes config + params
    │
    ▼
Tool Implementation
    │ → HTTP requests (reqwest)
    │ → File I/O
    │ → System calls
    │
    ▼
Result Formatting
    │ → serde_json::Value
    │ → CliResponse wrapper (if --json)
    │
    ▼
Output to stdout
```

### 2.3 Key Modules Deep Dive

#### Configuration System (`config.rs`)

Configuration uses a **dual-layer approach**:

1. **Config File** (`~/.sov-cli.toml`):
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

2. **CLI Flags** override file settings:
   ```bash
   sov-cli compute "test" --config /path/to/config.toml --port 9999
   ```

**Priority**: CLI flags > Config file > Defaults

#### Error Handling (`error.rs`)

We use a centralized error system with `SovaError`:

```rust
pub enum SovaError {
    ConfigError(String),           // Config loading/parsing failures
    ToolError {                    // Tool execution failures
        tool: String,
        message: String,
    },
    NetworkError(String),          // HTTP/network failures
    ValidationError(String),       // Input validation failures
    SerializationError(String),    // JSON/TOML serialization failures
}
```

**Best Practices:**
- Use `anyhow::Result` for application code
- Use `thiserror` for library error types
- Always add context with `.context()`:
  ```rust
  let content = fs::read_to_string(path)
      .context("Failed to read config file")?;
  ```

#### Runtime Dispatcher (`runtime/mod.rs`)

The runtime dispatcher handles tool execution with permission enforcement:

```rust
pub struct AdvancedDispatcher {
    policy: Box<dyn PermissionPolicy>,
    config: SovaConfig,
}

impl AdvancedDispatcher {
    pub async fn execute_tool_with_enforcer(
        &self,
        tool_name: &str,
        params: Value,
    ) -> Result<String, String> {
        // 1. Check permission policy
        match self.policy.check(tool_name, &params) {
            EnforcementResult::Denied(reason) => { ... }
            EnforcementResult::Allowed => { ... }
        }
    }
}
```

---

## 3. Adding a New Tool

This section provides a step-by-step guide for adding a new tool to sov-cli.

### 3.1 Tool Template

Every tool follows this structure:

```rust
//! My new tool for doing X.
//!
//! This module provides integration with SERVICE for doing OPERATION.

use anyhow::Result;
use serde_json::Value;

/// Run my_tool with the given parameters.
///
/// # Arguments
///
/// * `param1` - Description of parameter 1
/// * `param2` - Description of parameter 2
///
/// # Returns
///
/// A JSON value containing the operation result
///
/// # Errors
///
/// Returns an error if:
/// - Network request fails
/// - Response is invalid
pub async fn run_my_tool(
    param1: &str,
    param2: Option<&str>,
) -> Result<Value> {
    // Implementation here
    Ok(serde_json::json!({"status": "success"}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_my_tool_success() {
        let result = run_my_tool("test", None).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_my_tool_with_invalid_input() {
        let result = run_my_tool("", None).await;
        assert!(result.is_err());
    }
}
```

### 3.2 Step-by-Step: Adding a Tool

Let's add a hypothetical `weather` tool as an example.

#### Step 1: Create the Tool Module

Create `src/tools/weather.rs`:

```rust
//! Weather information tool.
//!
//! Fetches weather data from Open-Meteo API (no API key required).

use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct WeatherResponse {
    current_weather: Option<CurrentWeather>,
}

#[derive(Deserialize)]
struct CurrentWeather {
    temperature: f64,
    windspeed: f64,
}

pub async fn run_weather(location: &str) -> Result<Value> {
    let client = Client::new();
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current_weather=true",
        "52.52", "13.41" // Simplified - would geocode location
    );

    let resp = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await?;

    let weather: WeatherResponse = resp.json().await?;

    Ok(serde_json::json!({
        "status": "success",
        "location": location,
        "temperature": weather.current_weather.map(|w| w.temperature),
        "windspeed": weather.current_weather.map(|w| w.windspeed),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::ServerGuard;

    async fn setup_mock() -> ServerGuard {
        mockito::Server::new_async().await
    }

    #[tokio::test]
    async fn test_weather_success() {
        let mut server = setup_mock().await;
        let mock = server
            .mock("GET", "/v1/forecast")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"current_weather":{"temperature":15.3,"windspeed":12.5}}"#)
            .create_async()
            .await;

        let result = run_weather("Berlin").await;

        mock.assert_async().await;
        assert!(result.is_ok());
        let json = result.unwrap();
        assert_eq!(json["status"], "success");
    }
}
```

#### Step 2: Export from tools/mod.rs

Add to `src/tools/mod.rs`:

```rust
pub mod weather;  // Add this line
```

#### Step 3: Add to Runtime Dispatcher

Add the tool to `runtime/mod.rs` in the `execute_tool` method:

```rust
"weather" => {
    let location = params.get("location")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let result = crate::tools::weather::run_weather(location)
        .await
        .map_err(|e| e.to_string())?;
    Ok(json_pretty(&CliResponse::success(result)))
}
```

#### Step 4: Add Schema

Add to `runtime/mod.rs` in `export_schemas()`:

```rust
{
    "type": "function",
    "function": {
        "name": "weather",
        "description": "Get current weather information for a location",
        "parameters": {
            "type": "object",
            "properties": {
                "location": {
                    "type": "string",
                    "description": "City name or coordinates"
                }
            },
            "required": ["location"]
        }
    }
}
```

#### Step 5: Add CLI Command (Optional)

If you want a direct CLI command, add to `cmd/mod.rs`:

```rust
#[derive(Subcommand, Clone, Debug)]
pub enum Commands {
    /// Get weather information
    Weather {
        /// Location to get weather for
        location: String,
    },
    // ... other commands
}
```

Add handler in `dispatch()`:

```rust
Commands::Weather { location } => {
    tools::weather::run_weather(&location)
        .await
        .map_err(|e| e.to_string())
}
```

#### Step 6: Write Tests

Add unit tests in the tool module (as shown above).

Add integration test in `tests/integration_test.rs`:

```rust
#[tokio::test]
async fn test_weather_command() {
    let mut cmd = Command::cargo_bin("sov-cli").unwrap();
    cmd.arg("weather")
       .arg("Berlin")
       .assert()
       .success();
}
```

### 3.3 Testing Your New Tool

```bash
# Run tool-specific tests
cargo test weather

# Run all tests
cargo test

# Test the CLI command
cargo build
./target/debug/sov-cli weather "Berlin"
```

---

## 4. Running Tests Locally

### 4.1 Test Organization

sov-cli has three test categories:

| Test Type | Location | Purpose |
|-----------|----------|---------|
| **Unit Tests** | `src/**/*.rs` (in `#[cfg(test)]` modules) | Test individual functions |
| **Integration Tests** | `tests/*.rs` | Test CLI commands end-to-end |
| **CLI Tests** | `tests/cli_*.rs` | Test command-line interface |

### 4.2 Running Tests

```bash
# Run all tests
cargo test

# Run unit tests only
cargo test --lib

# Run integration tests only
cargo test --test '*'

# Run specific test
cargo test test_weather_success

# Run tests with output
cargo test -- --nocapture

# Run tests in release mode (faster)
cargo test --release

# Run tests with specific features
cargo test --features desktop
```

### 4.3 Test Organization by Module

| Module | Test File | Key Test Coverage |
|--------|-----------|-------------------|
| `compute.rs` | `src/tools/compute.rs` | Model detection, streaming, response parsing |
| `vision.rs` | `src/tools/vision.rs` | Image encoding, mode routing, timeouts |
| `search.rs` | `src/tools/search.rs` | SearXNG queries, result parsing |
| `github.rs` | `src/tools/github.rs` | Repo cloning, file mapping |
| `runtime/mod.rs` | `src/runtime/mod.rs` | Permission policy, dispatch, schema export |
| `config.rs` | `src/config.rs` | Config loading, validation, defaults |
| `cmd/mod.rs` | `tests/cli_integration.rs` | Command dispatch, argument parsing |

### 4.4 Writing Good Tests

Follow these patterns for test quality:

**Unit Test Example:**
```rust
#[tokio::test]
async fn test_parse_response_with_valid_json() {
    let input = r#"{"choices":[{"message":{"content":"Hello"}}]}"#;
    let json: Value = serde_json::from_str(input).unwrap();
    let result = parse_response_content(&json);

    assert_eq!(result, "Hello");
}

#[tokio::test]
async fn test_compute_timeout_returns_error() {
    let config = SovaConfig::default();
    let result = run_compute("test", 9999, &config).await;

    assert!(result.is_ok()); // compute wraps errors in JSON
    assert_eq!(result.unwrap()["status"], "error");
}
```

**Integration Test Example:**
```rust
#[tokio::test]
async fn test_search_command_with_query() {
    let mut cmd = Command::cargo_bin("sov-cli").unwrap();
    cmd.arg("search")
       .arg("rust programming")
       .env("SEARCH_URL", "http://localhost:8889")
       .assert()
       .success()
       .stdout(predicates::str::contains("results"));
}
```

### 4.5 Test Count

As of v2.1.0, sov-cli has **241 tests**. When adding new features:
- Write at least 2-3 unit tests per function
- Write 1 integration test per new command
- Maintain test coverage above 80%

---

## 5. Code Review Process

### 5.1 Before Submitting a PR

Run this checklist:

```bash
# 1. Format code
cargo fmt

# 2. Run linter
cargo clippy -- -D warnings

# 3. Run all tests
cargo test --all-features

# 4. Verify build
cargo build --release

# 5. Check documentation
cargo doc --no-deps --open
```

### 5.2 PR Submission Guidelines

1. **Branch Naming**: Use descriptive prefixes
   - `feature/add-weather-tool`
   - `fix/compute-timeout-handling`
   - `docs/update-architecture-md`
   - `refactor/improve-error-handling`

2. **Commit Messages**: Follow conventional commits
   ```
   feat: add weather information tool

   - Add weather.rs module with Open-Meteo integration
   - Add weather command to CLI
   - Add unit tests and integration tests
   - Update documentation

   Closes #123
   ```

3. **PR Description Template**:
   ```markdown
   ## Summary
   Brief description of changes.

   ## Changes
   - [ ] Added new feature X
   - [ ] Fixed bug Y
   - [ ] Updated documentation

   ## Testing
   - [ ] Unit tests pass
   - [ ] Integration tests pass
   - [ ] Manual testing completed

   ## Checklist
   - [ ] All tests pass
   - [ ] No clippy warnings
   - [ ] Code formatted
   - [ ] Documentation updated

   Related Issues: #123, #456
   ```

### 5.3 Review Criteria

Maintainers review PRs for:

| Criteria | Description |
|----------|-------------|
| **Correctness** | Code does what it claims |
| **Testing** | Adequate test coverage |
| **Style** | Follows Rust conventions |
| **Documentation** | Public APIs documented |
| **Performance** | No obvious performance issues |
| **Security** | No security vulnerabilities |

### 5.4 Response Time Expectations

- **Initial review**: 1-3 business days
- **Follow-up reviews**: 1-2 days after updates
- **Complex changes**: May require additional discussion

---

## 6. Release Process

### 6.1 Versioning

sov-cli follows **Semantic Versioning 2.0**:
- **MAJOR**: Incompatible API changes
- **MINOR**: New functionality (backwards compatible)
- **PATCH**: Bug fixes (backwards compatible)

Current version: **2.1.0**

### 6.2 Release Checklist

When preparing a release:

1. **Update Version Numbers**:
   - `Cargo.toml`: `version` field
   - `CHANGELOG.md`: Add release notes
   - `docs/RELEASE_NOTES_v{VERSION}.md`: Create release notes

2. **Run Full Test Suite**:
   ```bash
   cargo test --all-features
   cargo clippy -- -D warnings
   cargo fmt --check
   ```

3. **Build Release Binaries**:
   ```bash
   # Linux x86_64
   cargo build --release --target x86_64-unknown-linux-gnu

   # macOS
   cargo build --release --target x86_64-apple-darwin
   cargo build --release --target aarch64-apple-darwin

   # Windows
   cargo build --release --target x86_64-pc-windows-msvc
   ```

4. **Tag the Release**:
   ```bash
   git tag -a v2.2.0 -m "Release v2.2.0"
   git push origin v2.2.0
   ```

5. **Create GitHub Release**:
   - Go to GitHub Releases
   - Click "Draft a new release"
   - Select the tag
   - Paste release notes from `docs/RELEASE_NOTES_v{VERSION}.md`
   - Upload binaries

6. **Update Documentation**:
   - Update `README.md` with new features
   - Update `ARCHITECTURE.md` if architecture changed
   - Update this guide if process changed

### 6.3 CI/CD Pipeline

The `.github/workflows/ci.yml` automatically:

1. **On every push/PR**:
   - Runs `cargo check`
   - Runs `cargo clippy`
   - Runs `cargo test`
   - Runs `cargo fmt --check`

2. **On main branch push**:
   - Builds release binaries for all platforms
   - Uploads artifacts

3. **On tag push**:
   - Creates GitHub release
   - Attaches binary artifacts

---

## 7. Troubleshooting Common Development Issues

### 7.1 Build Issues

**Problem**: `cargo check` fails with "cannot find -lX11"

**Solution**: Install desktop dependencies:
```bash
sudo apt-get install libx11-dev libxtst-dev libxdo-dev
```

**Problem**: "error: linking with `cc` failed"

**Solution**: Install build tools:
```bash
sudo apt-get install build-essential
```

### 7.2 Test Failures

**Problem**: Tests fail with "connection refused"

**Solution**: Some tests require local services:
- SearXNG on port 8889: `docker run -p 8889:8080 searxng/searxng`
- LLM endpoint: Start your local model server

Skip integration tests if services unavailable:
```bash
cargo test --lib  # Only unit tests
```

**Problem**: Test timeout

**Solution**: Increase timeout in test:
```rust
let resp = client.get(url)
    .timeout(Duration::from_secs(60))  // Increase from default
    .send()
    .await?;
```

### 7.3 Linter Warnings

**Problem**: `clippy` warns about "must_use"

**Solution**: Add `#[must_use]` to functions:
```rust
#[must_use]
pub async fn run_tool() -> Result<Value> {
    // ...
}
```

**Problem**: "unused variable" warning

**Solution**: Prefix with underscore:
```rust
let _unused = "value";  // Explicitly ignore
```

### 7.4 Documentation Build

**Problem**: `cargo doc` fails with "cannot find type"

**Solution**: Add public type re-exports:
```rust
pub use crate::error::SovaError;
pub use crate::config::SovaConfig;
```

### 7.5 Feature Flag Issues

**Problem**: Desktop features don't work

**Solution**: Install system dependencies and rebuild:
```bash
sudo apt-get install libxdo-dev
cargo build --features desktop
```

### 7.6 CI Failures

**Problem**: CI passes locally but fails on GitHub

**Common causes**:
- Platform-specific code (Windows vs Linux)
- Different Rust versions
- Environment variables not set

**Solution**:
```bash
# Test with specific Rust version
rustup default stable
cargo test

# Test without environment-specific config
cargo test --no-default-features
```

---

## 8. Additional Resources

### 8.1 Documentation

- [README.md](../README.md) - User documentation
- [QUICKSTART.md](../QUICKSTART.md) - Getting started guide
- [ARCHITECTURE.md](../ARCHITECTURE.md) - Technical architecture
- [CHANGELOG.md](../CHANGELOG.md) - Version history
- [CONTRIBUTING.md](../CONTRIBUTING.md) - Basic contribution guidelines

### 8.2 External Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Tokio Documentation](https://tokio.rs/)
- [Clap Derive Guide](https://docs.rs/clap/latest/clap/_derive/index.html)
- [Serde Documentation](https://serde.rs/)

### 8.3 Getting Help

1. Check existing documentation
2. Search [GitHub Issues](https://github.com/sov-matrix/sov-cli/issues)
3. Create a new issue with the `question` label
4. Join our discussions (see [SUPPORT.md](../SUPPORT.md))

---

## 9. Quick Reference

### 9.1 Common Commands

```bash
# Development
cargo build              # Debug build
cargo build --release    # Optimized build
cargo test               # Run tests
cargo fmt                # Format code
cargo clippy             # Lint code
cargo doc --open         # Build & open docs

# Testing
cargo test --lib                    # Unit tests only
cargo test --test '*'               # Integration tests only
cargo test test_name                # Specific test
cargo test -- --nocapture           # Show output
cargo test --release                # Faster tests

# Features
cargo build --features desktop      # With desktop features
cargo test --all-features           # All features
```

### 9.2 Module Reference

| Module | Purpose | Key Functions |
|--------|---------|---------------|
| `config` | Configuration | `load_config()`, `SovaConfig::default()` |
| `error` | Error types | `SovaError` enum |
| `cmd` | CLI commands | `dispatch()`, `Commands` enum |
| `runtime` | Dispatcher | `AdvancedDispatcher::new_default()`, `execute_tool_with_enforcer()` |
| `tools::compute` | LLM inference | `run_compute()`, `run_compute_stream()` |
| `tools::vision` | Image analysis | `run_vision()` |
| `tools::search` | Web search | `run_web_search()` |
| `tools::github` | GitHub ops | `run_github_fetch()` |
| `tools::sys` | System ops | `run_sys_snapshot()`, `run_sys_act()` |

### 9.3 Template Snippets

**Async function with timeout**:
```rust
use tokio::time::{timeout, Duration};

pub async fn fetch_with_timeout(url: &str) -> Result<String> {
    let resp = timeout(
        Duration::from_secs(30),
        reqwest::get(url)
    ).await??;
    Ok(resp.text().await?)
}
```

**JSON response with metadata**:
```rust
use serde_json::json;
use chrono::Utc;

pub fn success_response(data: Value) -> Value {
    json!({
        "status": "success",
        "data": data,
        "meta": {
            "timestamp": Utc::now().to_rfc3339(),
            "version": env!("CARGO_PKG_VERSION")
        }
    })
}
```

**Error with context**:
```rust
use anyhow::{Context, Result};

pub fn load_file(path: &Path) -> Result<String> {
    fs::read_to_string(path)
        .context(format!("Failed to read file: {}", path.display()))?
}
```

---

## 10. Summary

This guide covers the essential knowledge for contributing to sov-cli:

1. **Environment**: Rust 1.70+, optional services for testing
2. **Architecture**: 17 modules, layered design, clear data flow
3. **Tool Development**: 6-step process from creation to testing
4. **Testing**: 3 categories (unit, integration, CLI), 241 tests
5. **Code Review**: PR guidelines, review criteria, response times
6. **Release**: Semantic versioning, CI/CD, checklist
7. **Troubleshooting**: Common issues and solutions

For questions or issues, please refer to [SUPPORT.md](../SUPPORT.md) or open a GitHub issue.

---

*Document version: 1.0*
*Last updated: 2026-04-23*
*Maintainer: Sovereign Matrix Project*
