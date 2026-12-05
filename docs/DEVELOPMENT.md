# Development Workflow Guide

This guide provides comprehensive documentation for developers working on sov-cli. It covers local development setup, testing procedures, debugging techniques, code style guidelines, contribution workflows, and common development tasks.

## Table of Contents

- [Local Development Setup](#local-development-setup)
- [Running Tests](#running-tests)
- [Debugging](#debugging)
- [Code Style and Formatting](#code-style-and-formatting)
- [Commit Message Conventions](#commit-message-conventions)
- [Pull Request Process](#pull-request-process)
- [Release Workflow for Maintainers](#release-workflow-for-maintainers)
- [Common Development Tasks](#common-development-tasks)

---

## Local Development Setup

### Prerequisites

Before setting up your development environment, ensure you have:

- **Rust toolchain**: Version 1.70 or later
  ```bash
  rustc --version
  cargo --version
  ```

- **Git**: For version control
  ```bash
  git --version
  ```

### Manual Setup (Recommended for Active Development)

While `scripts/dev_setup.sh` automates the process, manual setup gives you more control and understanding of your environment.

#### 1. Clone the Repository

```bash
git clone https://github.com/sov-matrix/sov-cli.git
cd sov-cli
```

#### 2. Install Rust Components

```bash
# Install stable Rust toolchain
rustup install stable
rustup default stable

# Add essential components
rustup component add rustfmt clippy rust-analyzer

# Verify installation
cargo --version
rustfmt --version
```

#### 3. Install Development Tools

**Optional but Recommended:**

```bash
# cargo-watch - for auto-reload during development
cargo install cargo-watch

# cargo-tarpaulin - for code coverage
cargo install cargo-tarpaulin

# hyperfine - for benchmarking
cargo install hyperfine

# cargo-audit - for security auditing
cargo install cargo-audit
```

#### 4. Build the Project

```bash
# Development build (faster compilation, less optimization)
cargo build

# Verify build
./target/debug/sov-cli --help
```

#### 5. Run Initial Tests

```bash
# Quick syntax check
cargo check

# Run all tests
cargo test

# Check formatting
cargo fmt --check

# Run linter
cargo clippy --all-targets -- -D warnings
```

#### 6. Optional: Desktop Features

For desktop automation development:

```bash
# Build with desktop features
cargo build --features desktop

# Install system dependencies (Linux/Debian)
sudo apt-get install libxdo-dev

# Install system dependencies (macOS)
# Desktop features work out of the box on macOS
```

### Differences from dev_setup.sh

The `scripts/dev_setup.sh` script automates the above process but:

- **dev_setup.sh** installs ALL optional tools (tarpaulin, hyperfine, cargo-watch)
- **Manual setup** lets you choose which tools to install
- **dev_setup.sh** runs full test suite at the end (can be slow)
- **Manual setup** allows iterative testing during setup

Choose manual setup if you:
- Want to understand your development environment
- Prefer to install tools incrementally
- Are working on a specific feature and don't need the full toolchain

Use dev_setup.sh if you:
- Setting up a fresh development machine
- Want a complete, verified environment in one command
- Are new to the project

### Development Environment Verification

Verify your setup is correct:

```bash
# Run the built-in health check
cargo run -- doctor

# Expected output shows:
# - Rust version
# - Config file location
# - All tool schemas registered
# - No errors
```

---

## Running Tests

### Test Organization

sov-cli has three types of tests:

1. **Unit Tests**: Located in each source file (`#[cfg(test)]` modules)
2. **Integration Tests**: Located in `tests/` directory
3. **CLI Tests**: Test command-line interface behavior

### Running All Tests

```bash
# Run all tests (unit + integration)
cargo test

# Run tests with output
cargo test -- --nocapture

# Run tests in release mode (faster execution)
cargo test --release
```

### Running Specific Tests

```bash
# Run specific test module
cargo test cli_basics

# Run specific test function
cargo test test_version_command

# Run tests in a specific file
cargo test --test cli_basics
```

### Running Tests with Features

```bash
# Run tests with desktop features
cargo test --features desktop

# Run tests with all features
cargo test --all-features
```

### Integration Test Files

The project includes comprehensive integration tests:

```
tests/
├── cli_basics.rs          # Basic CLI functionality
├── cli_integration.rs     # Command integration tests
├── config_integration.rs  # Configuration management
├── error_recovery.rs      # Error handling scenarios
├── search_pipeline.rs     # Search workflow tests
├── shell_integration.rs   # Shell command tests
├── vision_integration.rs  # Vision backend tests
└── edge_cases.rs          # Edge case and corner cases
```

### Running Test Categories

```bash
# Run only CLI tests
cargo test --test cli_basics --test cli_integration

# Run only configuration tests
cargo test --test config_integration

# Run only vision tests
cargo test --test vision_integration
```

### Test Output Interpretation

```bash
# Running: cargo test
# Output format:
#   running X tests
#   test test_name ... ok (passed)
#   test test_name ... FAILED (failed)
#   test result: ok. X passed; Y failed; Z skipped
```

### Debugging Failed Tests

```bash
# Run single test with full output
cargo test test_name -- --nocapture --exact

# Run tests with backtrace
RUST_BACKTRACE=1 cargo test

# Run tests with full backtrace
RUST_BACKTRACE=full cargo test
```

### Coverage Reports

```bash
# Generate coverage report (requires cargo-tarpaulin)
cargo tarpaulin --all-features --output-dir coverage

# Or use the provided script
./scripts/coverage_report.sh
```

---

## Debugging

### Logging and Debug Output

#### Using env_logger

Add `env_logger` to dev-dependencies in `Cargo.toml`:

```toml
[dev-dependencies]
env_logger = "0.10"
```

Initialize logger in your code:

```rust
fn main() {
    env_logger::init();
    // Your code here
}
```

Run with log output:

```bash
RUST_LOG=debug cargo run -- <command>
RUST_LOG=trace cargo run -- <command>  # More verbose
```

#### Using eprintln! for Debug Output

```rust
pub fn my_function(input: &str) -> Result<String> {
    eprintln!("DEBUG: Input received: {}", input);
    // Your code
    eprintln!("DEBUG: Processing complete");
    Ok(result)
}
```

### Using Rust Debugger

#### Using lldb (macOS)

```bash
# Build with debug symbols
cargo build

# Start debugger
lldb target/debug/sov-cli

# Set breakpoints and run
(lldb) breakpoint set --name main
(lldb) run --help
(lldb) bt  # Backtrace
```

#### Using gdb (Linux)

```bash
# Build with debug symbols
cargo build

# Start debugger
gdb target/debug/sov-cli

# Set breakpoints and run
(gdb) break main
(gdb) run --help
(gdb) bt  # Backtrace
```

### Using rust-lldb / rust-gdb

```bash
# Use Rust-specific debuggers (better Rust support)
rust-lldb target/debug/sov-cli
rust-gdb target/debug/sov-cli
```

### Using rust-analyzer (VS Code)

1. Install rust-analyzer extension
2. Open project in VS Code
3. Use "Debug" button or F5
4. Set breakpoints in editor
5. Inspect variables in debug panel

### Debugging Common Issues

#### Panic with "index out of bounds"

```bash
# Run with backtrace to see exact location
RUST_BACKTRACE=1 cargo run
```

#### "Too many open files" error

```bash
# Increase file descriptor limit (Linux/macOS)
ulimit -n 4096
```

#### Compilation errors after dependency update

```bash
# Clean build artifacts
cargo clean

# Rebuild
cargo build
```

#### Test hangs or timeout

```bash
# Run with timeout
timeout 60 cargo test

# Or use tokio's timeout in tests
use tokio::time::{timeout, Duration};

let result = timeout(Duration::from_secs(5), async_operation()).await;
```

### Memory Profiling

For memory leak detection:

```bash
# Use valgrind (Linux)
valgrind --leak-check=full target/debug/sov-cli <command>

# Use heaptrack (Linux)
heaptrack target/debug/sov-cli <command>

# View results
heaptrack_print <heaptrack-output-file>
```

---

## Code Style and Formatting

### Automatic Formatting

We use `rustfmt` for consistent code formatting:

```bash
# Format all files
cargo fmt

# Check formatting without making changes (CI uses this)
cargo fmt --check
```

### Formatting Configuration

The project uses default `rustfmt` settings. To customize, create `rustfmt.toml`:

```toml
# Example rustfmt.toml
max_width = 100
hard_tabs = false
tab_spaces = 4
```

### Linting with Clippy

Clippy catches common mistakes and suggests improvements:

```bash
# Run clippy
cargo clippy --all-targets --all-features

# Run clippy with warnings as errors (CI uses this)
cargo clippy --all-targets --all-features -- -D warnings

# Fix clippy suggestions automatically
cargo clippy --fix --allow-dirty --allow-staged
```

### Common Clippy Lints

- **unwrap() calls**: Use proper error handling instead
- **clone() on Copy types**: Unnecessary copy
- **verbose_bit_mask**: Simplify bit operations
- **len_zero**: Use `is_empty()` instead of `len() == 0`

### Code Style Guidelines

#### Naming Conventions

```rust
// Functions and variables: snake_case
fn process_user_data() { }
let user_name = "Alice";

// Types and structs: PascalCase
struct UserData { }
enum ResponseStatus { }

// Constants: SCREAMING_SNAKE_CASE
const MAX_RETRIES: u32 = 3;
const DEFAULT_TIMEOUT: u64 = 30;

// Traits: PascalCase, descriptive names
trait JsonSerializable { }
```

#### Error Handling

```rust
// Prefer Result over unwrap()
let value = some_operation()
    .context("Failed to get value")?;

// Use anyhow::Result for application code
use anyhow::{Result, Context};

pub fn process_data(input: &str) -> Result<Vec<String>> {
    let data = parse_input(input)
        .context("Failed to parse input")?;
    Ok(data)
}

// Use thiserror for library error types
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProcessingError {
    #[error("Invalid input format")]
    InvalidFormat,
    #[error("Network timeout")]
    Timeout,
}
```

#### Documentation Comments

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

#### Line Length

- **Maximum line length**: 100 characters
- Use the lint script to check: `./scripts/lint.sh`

#### Import Organization

```rust
// 1. Standard library imports
use std::collections::HashMap;
use std::path::PathBuf;

// 2. Third-party imports
use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};

// 3. Local imports
use crate::config::SovaConfig;
use crate::error::SovaError;
```

---

## Commit Message Conventions

We follow conventional commit format:

### Commit Message Structure

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Commit Types

- **feat**: New feature
- **fix**: Bug fix
- **docs**: Documentation changes
- **style**: Code style changes (formatting, no logic change)
- **refactor**: Code refactoring
- **test**: Adding or updating tests
- **chore**: Maintenance tasks
- **perf**: Performance improvements
- **ci**: CI/CD changes

### Examples

```bash
# Feature
git commit -m "feat(compute): add streaming support for compute tool"

# Bug fix
git commit -m "fix(vision): handle timeout errors in ocr backend"

# Documentation
git commit -m "docs(readme): update installation instructions for macOS"

# Refactoring
git commit -m "refactor(config): simplify config loading logic"

# Tests
git commit -m "test(search): add integration tests for search pipeline"
```

### Commit Message Guidelines

1. **Subject line**: 50 characters or less
2. **Use imperative mood**: "Add" not "Added" or "Adds"
3. **Don't end with period**
4. **Body**: Wrap at 72 characters
5. **Explain what and why**, not how
6. **Reference issues**: `Closes #123` or `Refs #456`

### Good Example

```
feat(tools): add unified_search tool

Implements a new unified_search tool that combines results from
multiple search backends (web, local, cache) into a single
response with deduplication and relevance scoring.

This addresses user feedback about having to run multiple
search commands to get comprehensive results.

Closes #234
```

### Bad Example

```
Fixed stuff
```

---

## Pull Request Process

### Creating a Pull Request

#### 1. Create a Branch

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

#### 2. Make Your Changes

- Write clear, concise code
- Add tests for new functionality
- Update documentation
- Commit frequently with clear messages

#### 3. Test Your Changes

```bash
# Run all checks locally before pushing
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo check
```

#### 4. Push and Create PR

```bash
git push origin feature/your-feature-name
```

Then create a Pull Request on GitHub.

### Pull Request Description Template

```markdown
## Summary
Brief description of what this PR does and why.

## Changes
- List of key changes
- Keep it concise but comprehensive

## Testing
- How you tested your changes
- Test commands you ran
- Any manual testing performed

## Checklist
- [ ] All tests pass: `cargo test`
- [ ] No clippy warnings: `cargo clippy -- -D warnings`
- [ ] Code is formatted: `cargo fmt --check`
- [ ] Added tests for new functionality
- [ ] Updated documentation
- [ ] Commits follow message conventions

## Related Issues
Closes #123
Refs #456
```

### PR Review Process

1. **Automated Checks**: CI runs tests, formatting, linting
2. **Code Review**: Maintainers review your code
3. **Address Feedback**: Make requested changes
4. **Approval**: Once approved, PR can be merged

### Addressing Review Feedback

```bash
# Make requested changes
# Commit them
git add .
git commit -m "fix(address feedback): clarify error messages"

# Push to same branch
git push origin feature/your-feature-name
```

### CI/CD Pipeline

The PR triggers these checks:

1. **Format check**: `cargo fmt --check`
2. **Clippy**: `cargo clippy --all-targets --all-features -- -D warnings`
3. **Tests**: `cargo test --all-features`
4. **Build**: `cargo build --release`

All checks must pass before merging.

---

## Release Workflow for Maintainers

### Release Checklist

Before creating a release:

1. **Version Update**
   ```bash
   # Update version in Cargo.toml
   version = "X.Y.Z"
   ```

2. **Update CHANGELOG.md**
   ```markdown
   ## [X.Y.Z] - YYYY-MM-DD
   ### Added
   - New features
   ### Changed
   - Changes to existing features
   ### Fixed
   - Bug fixes
   ```

3. **Run Full Test Suite**
   ```bash
   cargo test --all-features
   ```

4. **Create Release Build**
   ```bash
   ./scripts/build-release.sh
   ```

5. **Verify Release Artifacts**
   ```bash
   ./scripts/verify-release.sh
   ```

6. **Generate Completions**
   ```bash
   ./scripts/generate_completions.sh
   ```

7. **Create Git Tag**
   ```bash
   git tag -a vX.Y.Z -m "Release vX.Y.Z"
   git push origin vX.Y.Z
   ```

8. **Create GitHub Release**
   - Go to GitHub Releases
   - Click "Draft a new release"
   - Select the tag
   - Upload release artifacts
   - Copy CHANGELOG entry to release notes
   - Publish release

### Release Build Process

The `scripts/build-release.sh` script:

1. Builds with optimizations (LTO, strip)
2. Builds for multiple targets (Linux, macOS, Windows, ARM64)
3. Generates release artifacts
4. Calculates checksums

### Release Verification

The `scripts/verify-release.sh` script:

1. Downloads release artifacts
2. Verifies checksums
3. Runs smoke tests on binaries
4. Validates version information
5. Tests shell completions

### Post-Release Tasks

1. **Update Documentation**
   - Update version references in docs
   - Update installation instructions

2. **Announce Release**
   - Post to GitHub Discussions
   - Update project website
   - Notify users via release notes

3. **Monitor Issues**
   - Watch for release-specific bugs
   - Address critical issues quickly
   - Prepare patch release if needed

---

## Common Development Tasks

### Adding a New Tool

#### 1. Create Tool Module

```rust
// src/tools/my_tool.rs
use anyhow::Result;
use serde_json::Value;

pub async fn execute(input: &str, config: &Value) -> Result<String> {
    // Your tool logic here
    Ok("result".to_string())
}
```

#### 2. Export from mod.rs

```rust
// src/tools/mod.rs
pub mod my_tool;
```

#### 3. Add Command Variant

```rust
// src/cmd/mod.rs
#[derive(Subcommand, Clone, Debug)]
pub enum Commands {
    /// My tool description
    MyTool {
        /// Input argument
        input: String,
    },
    // ... other commands
}
```

#### 4. Add Dispatch Logic

```rust
// src/cmd/mod.rs
pub async fn dispatch(cmd: Commands, config: &SovaConfig) -> String {
    match cmd {
        Commands::MyTool { input } => {
            tools::my_tool::execute(&input, &config.into()).await
                .unwrap_or_else(|e| error_response(&e.to_string()))
        }
        // ... other commands
    }
}
```

#### 5. Add Tests

```rust
// tests/my_tool_tests.rs
#[tokio::test]
async fn test_my_tool_basic() {
    let result = tools::my_tool::execute("test", &serde_json::json!({})).await;
    assert!(result.is_ok());
}
```

#### 6. Update Documentation

- Add tool description to README.md
- Add example usage to docs/TUTORIALS.md
- Update tool schema in runtime/mod.rs

### Adding a Configuration Option

#### 1. Add to Config Struct

```rust
// src/config.rs
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct SovaConfig {
    // ... existing fields

    #[serde(default = "default_my_option")]
    pub my_option: Option<String>,
}

fn default_my_option() -> Option<String> {
    Some("default_value".to_string())
}
```

#### 2. Add Accessor Method

```rust
// src/config.rs
impl SovaConfig {
    pub fn get_my_option(&self) -> String {
        self.my_option.clone().unwrap_or_else(|| "default_value".to_string())
    }
}
```

#### 3. Add Config Subcommand (for CLI)

```rust
// src/cmd/mod.rs - ConfigCommands enum
#[derive(Subcommand, Clone, Debug)]
pub enum ConfigCommands {
    /// Set my_option value
    SetMyOption {
        /// Value to set
        value: String,
    },
    // ... other config commands
}
```

#### 4. Add Tests

```rust
// tests/config_integration.rs
#[tokio::test]
async fn test_config_my_option() {
    let config = SovaConfig::default();
    assert_eq!(config.get_my_option(), "default_value");
}
```

### Adding a New Dependency

#### 1. Add to Cargo.toml

```toml
[dependencies]
new_dependency = "1.0"
```

#### 2. Use in Code

```rust
use new_dependency::SomeType;

pub fn my_function() -> Result<()> {
    let value = new_dependency::do_something();
    Ok(())
}
```

#### 3. Update Documentation

```toml
# Cargo.toml - add comment explaining purpose
[dependencies]
# HTTP client with async support
reqwest = { version = "0.12", features = ["json", "rustls-tls"] }
```

#### 4. Run Audit

```bash
# Check for security vulnerabilities
cargo audit
```

### Adding Integration Tests

#### 1. Create Test File

```rust
// tests/my_integration.rs
use assert_cmd::Command;

#[tokio::test]
async fn test_my_command() {
    let mut cmd = Command::cargo_bin("sov-cli").unwrap();
    cmd.arg("mycommand")
       .arg("test")
       .assert()
       .success();
}
```

#### 2. Add Test Utilities

```rust
// tests/common/mod.rs
pub fn setup_test_config() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    // Setup test config
    dir
}
```

#### 3. Run Tests

```bash
cargo test --test my_integration
```

### Debugging Performance Issues

#### 1. Use Flamegraph

```bash
# Install flamegraph
cargo install flamegraph

# Generate flamegraph
cargo flamegraph --bin sov-cli -- <command>
```

#### 2. Use Criterion for Benchmarks

```toml
[dev-dependencies]
criterion = "0.5"
```

```rust
// benches/my_benchmark.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_my_function(c: &mut Criterion) {
    c.bench_function("my_function", |b| {
        b.iter(|| my_function(black_box("input")))
    });
}

criterion_group!(benches, benchmark_my_function);
criterion_main!(benches);
```

#### 3. Run Benchmarks

```bash
# Run specific benchmark
cargo bench --bench my_benchmark

# Run all benchmarks
cargo bench
```

### Updating Dependencies

#### 1. Check for Updates

```bash
# Check for outdated dependencies
cargo outdated
```

#### 2. Update Dependencies

```bash
# Update all dependencies
cargo update

# Update specific dependency
cargo update dependency_name
```

#### 3. Verify Changes

```bash
# Run full test suite
cargo test --all-features

# Check for breaking changes
cargo check
```

#### 4. Update Lockfile

```bash
# Commit Cargo.lock if changes are intentional
git add Cargo.lock
git commit -m "chore(deps): update dependencies"
```

---

## Additional Resources

### Documentation

- **README.md**: General project overview
- **ARCHITECTURE.md**: System architecture and design
- **CONTRIBUTING.md**: Contribution guidelines
- **API_REFERENCE.md**: Complete API documentation
- **TUTORIALS.md**: Usage tutorials and examples

### Tools and Scripts

- **scripts/dev_setup.sh**: Automated development setup
- **scripts/lint.sh**: Comprehensive linting
- **scripts/bench.sh**: Performance benchmarking
- **scripts/coverage_report.sh**: Code coverage reports

### External Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Tokio Documentation](https://tokio.rs/)
- [Clippy Lints](https://rust-lang.github.io/rust-clippy/)

---

## Getting Help

If you encounter issues during development:

1. Check existing documentation
2. Search GitHub issues
3. Ask in GitHub Discussions
4. Create a new issue with the `question` label

For security vulnerabilities, see SECURITY.md for disclosure process.

---

Happy hacking! 🚀
