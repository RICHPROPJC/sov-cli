# Contributing to Sovereign CLI

Thank you for your interest in contributing to Sovereign CLI (sov-cli)! This document provides guidelines and instructions for contributors.

## Table of Contents

- [Getting Started](#getting-started)
- [Development Workflow](#development-workflow)
- [Code Style Guidelines](#code-style-guidelines)
- [Testing Requirements](#testing-requirements)
- [Pull Request Checklist](#pull-request-checklist)
- [Common Patterns](#common-patterns)
- [Getting Help](#getting-help)

---

## Getting Started

### Prerequisites

Before contributing, ensure you have the following installed:

- **Rust**: Version 1.70 or later
  ```bash
  rustc --version
  cargo --version
  ```

- **Local AI Models** (for testing):
  - Vision models: Ports 8086 (see/ocr) and 8088 (agent)
  - Compute model: Port 8083
  - See README.md for model setup instructions

- **SearXNG**: Local search instance on port 8889
  ```bash
  # Example docker run for testing
  docker run -d -p 8889:8080 searxng/searxng
  ```

### Setting Up Your Development Environment

1. **Fork and Clone the Repository**
   ```bash
   # Fork the repository on GitHub, then clone your fork
   git clone https://github.com/YOUR_USERNAME/sov-cli.git
   cd sov-cli
   ```

2. **Install Dependencies**
   ```bash
   # Fetch all dependencies
   cargo fetch
   ```

3. **Run Initial Checks**
   ```bash
   # Verify the build
   cargo check

   # Run all tests
   cargo test

   # Check formatting
   cargo fmt --check

   # Run linter
   cargo clippy -- -D warnings
   ```

4. **Build for Development**
   ```bash
   cargo build
   ```

5. **Test Your Build**
   ```bash
   ./target/debug/sov-cli --help
   ```

### Optional: Desktop Features

If you're working on desktop automation features:

```bash
cargo build --features desktop
```

This enables the `enigo` and `screenshots` crates for GUI automation.

---

## Project Structure

The sov-cli codebase consists of 17 modules organized as follows:

### Core Application Modules

- **main.rs** - Application entry point, CLI initialization, and main event loop
- **config.rs** - Configuration management (loading from TOML, saving, validation, runtime accessors)
- **error.rs** - Structured error types using thiserror (SovaError enum with ConfigError, ToolError, NetworkError, ValidationError, SerializationError variants)
- **cmd/mod.rs** - CLI command definitions and dispatch logic using Clap derive macros ( Commands enum with 13 subcommands)

### Tool Implementation Modules (src/tools/)

- **tools/compute.rs** - Local LLM inference via HTTP proxy to model server
- **tools/github.rs** - GitHub repository cloning and directory structure mapping
- **tools/huggingface.rs** - HuggingFace model and dataset file downloads
- **tools/local.rs** - Local file reading with format auto-detection
- **tools/search.rs** - Web search via SearXNG instance integration
- **tools/shell.rs** - Shell command execution with timeout handling and output capture
- **tools/sys.rs** - System snapshot capture and desktop automation (mouse, keyboard) with optional desktop feature
- **tools/unified_search.rs** - Unified search combining multiple search sources and formats
- **tools/vision.rs** - Vision model inference with three modes (see, ocr, agent)
- **tools/web.rs** - Web content fetching and rendered text extraction
- **tools/mod.rs** - Tool module exports and wrapper functions for runtime integration

### Runtime and Schema Modules

- **runtime/mod.rs** - Permission policy system, advanced tool dispatcher, and schema export for agent integration
- **schemas/mod.rs** - Response wrapper types (CliResponse) for consistent JSON output formatting

---

## Development Workflow

We follow a typical Git-based workflow:

### 1. Create a Branch

Always create a new branch for your work:

```bash
git checkout -b feature/your-feature-name
# or
git checkout -b fix/issue-number-description
```

Branch naming conventions:
- `feature/` - New features
- `fix/` - Bug fixes
- `docs/` - Documentation updates
- `refactor/` - Code refactoring
- `test/` - Test improvements

### 2. Make Your Changes

- Write clear, concise code following our [Code Style Guidelines](#code-style-guidelines)
- Add tests for your changes (see [Testing Requirements](#testing-requirements))
- Update documentation if needed
- Commit frequently with clear messages

### 3. Test Your Changes

Before committing, always run:

```bash
# Fast syntax check
cargo check

# Run all tests
cargo test

# Format code
cargo fmt

# Lint code
cargo clippy -- -D warnings
```

All tests must pass and clippy should have no warnings.

### 4. Commit Your Changes

Use clear, descriptive commit messages:

```bash
git add .
git commit -m "feat: add new vision analysis mode"
```

Commit message conventions:
- `feat:` - New feature
- `fix:` - Bug fix
- `docs:` - Documentation change
- `refactor:` - Code refactoring
- `test:` - Adding or updating tests
- `chore:` - Maintenance tasks

### 5. Push and Create Pull Request

```bash
git push origin feature/your-feature-name
```

Then create a Pull Request on GitHub with:
- Clear title describing the change
- Description of what you changed and why
- Reference to any related issues
- Screenshots if applicable (for UI changes)

---

## Code Style Guidelines

### General Rust Conventions

1. **Follow rustfmt**
   ```bash
   cargo fmt
   ```
   We use the default Rust formatter. Don't fight it!

2. **Use Result<T, E> Instead of unwrap()**
   ```rust
   // BAD
   let value = some_operation().unwrap();

   // GOOD
   let value = some_operation()
       .context("Failed to get value")?;
   ```

3. **Prefer `anyhow::Result` for Application Code**
   ```rust
   use anyhow::{Result, Context};

   pub fn process_data(input: &str) -> Result<Vec<String>> {
       let data = parse_input(input)
           .context("Failed to parse input")?;
       Ok(data)
   }
   ```

4. **Use `thiserror` for Library Errors**
   If you're creating error types for public APIs:
   ```rust
   use thiserror::Error;

   #[derive(Error, Debug)]
   pub enum ProcessingError {
       #[error("Invalid input format")]
       InvalidFormat,
       #[error("Network timeout")]
       Timeout,
   }
   ```

### File Organization

- **Single Responsibility**: Each file should have one clear purpose
- **Module Size**: Keep modules under 500 lines when possible
- **Public API**: Keep public APIs minimal and well-documented

### Naming Conventions

```rust
// Functions and variables: snake_case
fn process_user_data() { }
let user_name = "Alice";

// Types and Structs: PascalCase
struct UserData { }
enum ResponseStatus { }

// Constants: SCREAMING_SNAKE_CASE
const MAX_RETRIES: u32 = 3;

// Traits: PascalCase, descriptive names
trait JsonSerializable { }
```

### Comments and Documentation

```rust
/// Processes the input data and returns structured results.
///
/// # Arguments
///
/// * `input` - The input string to process
/// * `options` - Optional processing configuration
///
/// # Returns
///
/// Returns a `Result` containing `ProcessedData` on success.
///
/// # Errors
///
/// Returns an error if:
/// - The input format is invalid
/// - Processing timeout occurs
///
/// # Example
///
/// ```rust
/// let result = process_data("input", None)?;
/// ```
pub fn process_data(input: &str, options: Option<Options>) -> Result<ProcessedData> {
    // Implementation...
}
```

Inline comments should explain **why**, not **what**:

```rust
// GOOD: Explains reasoning
// Use buffered reading for large files to avoid memory issues
let reader = BufReader::new(file);

// BAD: Just restates the code
// Create a buffered reader
let reader = BufReader::new(file);
```

---

## Testing Requirements

### Test Coverage

We aim for high test coverage. All new code must include tests.

### Unit Tests

Add unit tests in the same file using `#[cfg(test)]`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_process_success() {
        let input = "test input";
        let result = process_data(input).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_process_with_empty_input() {
        let result = process_data("").await;
        assert!(result.is_err());
    }
}
```

### Integration Tests

Integration tests go in the `tests/` directory:

```rust
// tests/integration/search_pipeline.rs
use assert_cmd::Command;

#[tokio::test]
async fn test_search_command() {
    let mut cmd = Command::cargo_bin("sov-cli").unwrap();
    cmd.arg("search")
       .arg("test query")
       .assert()
       .success();
}
```

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_process_success

# Run tests with output
cargo test -- --nocapture

# Run tests in release mode (faster)
cargo test --release
```

### Test Organization

- **Unit tests**: Test individual functions in isolation
- **Integration tests**: Test command-line interface and end-to-end flows
- **Mock external dependencies**: Use `mockito` crate for HTTP mocking

---

## Pull Request Checklist

Before submitting a PR, verify:

- [ ] All tests pass: `cargo test`
- [ ] No clippy warnings: `cargo clippy -- -D warnings`
- [ ] Code is formatted: `cargo fmt --check`
- [ ] Added tests for new functionality
- [ ] Updated documentation (README, inline docs)
- [ ] Commits follow our message conventions
- [ ] PR description clearly explains the change
- [ ] Linked to any related issues

### PR Review Process

1. **Automated Checks**: CI will run tests, formatting, and linting
2. **Code Review**: Maintainers will review your code
3. **Address Feedback**: Make requested changes
4. **Approval and Merge**: Once approved, your PR will be merged

---

## Common Patterns

### Async/Await with Tokio

All async operations use Tokio:

```rust
use tokio::time::{timeout, Duration};

pub async fn fetch_with_timeout(url: &str) -> Result<String> {
    let response = timeout(
        Duration::from_secs(30),
        reqwest::get(url)
    ).await
    .context("Request timeout")?
    .context("Network error")?;

    let body = response.text().await?;
    Ok(body)
}
```

### Error Handling with Context

Always add context to errors:

```rust
use anyhow::{Context, Result};

pub fn load_config(path: &Path) -> Result<Config> {
    let content = fs::read_to_string(path)
        .context(format!("Failed to read config file: {}", path.display()))?;

    let config: Config = toml::from_str(&content)
        .context("Failed to parse config TOML")?;

    Ok(config)
}
```

### JSON Response Format

All commands return structured JSON:

```rust
use serde_json::json;

pub fn success_response(data: serde_json::Value) -> String {
    json!({
        "status": "success",
        "data": data,
        "meta": {
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "host": gethostname::gethostname().to_string_lossy().to_string()
        }
    }).to_string()
}

pub fn error_response(message: &str) -> String {
    json!({
        "status": "error",
        "error": message
    }).to_string()
}
```

### Command Dispatch Pattern

When adding new commands:

1. Add variant to `Commands` enum in `src/cmd/mod.rs`:

```rust
#[derive(Subcommand, Clone, Debug)]
pub enum Commands {
    /// Your new command description
    NewCommand {
        /// Argument description
        arg: String,
    },
    // ... existing commands
}
```

2. Add handler in `dispatch()` function:

```rust
pub async fn dispatch(cmd: Commands, config: &SovaConfig) -> String {
    match cmd {
        // ... existing commands
        Commands::NewCommand { arg } => {
            tools::new_command::execute(&arg, config).await
        }
    }
}
```

3. Implement in `src/tools/new_command.rs`:

```rust
use anyhow::Result;
use crate::config::SovaConfig;

pub async fn execute(arg: &str, config: &SovaConfig) -> String {
    match process(arg).await {
        Ok(result) => success_response(result),
        Err(e) => error_response(&e.to_string()),
    }
}
```

### HTTP Client with reqwest

For HTTP operations:

```rust
use reqwest::Client;
use anyhow::Result;

pub async fn fetch_url(url: &str) -> Result<String> {
    let client = Client::new();
    let response = client
        .get(url)
        .timeout(Duration::from_secs(30))
        .header("User-Agent", "sov-cli/2.0.0")
        .send()
        .await?
        .error_for_status()?;

    let body = response.text().await?;
    Ok(body)
}
```

---

## Getting Help

### Resources

- **README.md**: General project overview and usage
- **QUICKSTART.md**: Getting started guide with examples
- **ARCHITECTURE.md**: System architecture and design
- **INTEGRATION_TESTS.md**: Integration test plans

### Asking Questions

If you have questions:

1. Check existing documentation
2. Search existing issues and PRs
3. Create a new issue with the `question` label

### Reporting Bugs

When reporting bugs, include:

- Rust version (`rustc --version`)
- Operating system
- Steps to reproduce
- Expected vs actual behavior
- Relevant logs or error messages

### Feature Requests

For feature requests:

- Explain the use case
- Suggest a proposed solution
- Consider if it fits the project scope
- Be open to discussion

---

## Additional Guidelines

### Performance Considerations

- Use async/await for I/O operations
- Avoid blocking the runtime
- Consider memory usage for large files
- Profile before optimizing

### Security Considerations

- Validate all user input
- Don't log sensitive data
- Use TLS for network connections
- Follow principle of least privilege

### Documentation

- Keep README up to date
- Add examples for new features
- Document breaking changes
- Update CHANGELOG.md

---

## License

By contributing to Sovereign CLI, you agree that your contributions will be licensed under the same license as the project.

---

Thank you for contributing to Sovereign CLI! We appreciate your help in making this project better.
