# Changelog

All notable changes to sov-cli will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.1.0] - 2026-04-23

### Added
- **`sov-cli version` subcommand**: Displays detailed build information including version, git commit, build date, and Rust toolchain version (S73)
- **`sov-cli config validate` subcommand**: Validates configuration values and reports errors (S126)
- **`sov-cli doctor --verbose` flag**: Displays additional diagnostic information including config file path, all configured endpoints with ports, feature flags (desktop), and binary version (S132)
- **Config save/set capability**: Runtime configuration persistence with `--key`/`--value` flags for modifying config values (S59)
- **`config delete` subcommand**: Removes configuration keys by name with validation (S100)
- **`--stream` flag for compute**: Enable streaming output for compute subcommand for real-time results (S67)
- **`sov-cli tools list` command**: Lists all available tools with their descriptions and schemas (S76)
- **Shell completion generation**: `completion` subcommand with support for bash, zsh, fish, elvish, and powershell (S77)
- **`--output` flag (json/text)**: Control output format for all commands (S119)
- **`--quiet` flag**: Suppress non-essential output (S104)
- **Release build script**: Automated release binary creation with verification (S81)
- **Config integration test**: Full round-trip test for config set/save/load operations (S84)
- **CI GitHub Actions workflow**: Automated testing and CI/CD pipeline (S120)
- **examples/ directory**: Practical usage examples and documentation (S117)
- **Rustdoc module comments**: Comprehensive documentation for all public modules (S127)
- **SovaError typed errors**: Structured error types for config, vision, search, compute, web, and github modules (S118, S121, S122, S124, S125)

### Changed
- **Structured error handling**: All tool modules now use `SovaError` instead of bare `anyhow::anyhow!()`:
  - `src/config.rs`: SovaError integration (S118)
  - `src/tools/compute.rs`: SovaError integration (S121)
  - `src/tools/vision.rs` and `src/tools/search.rs`: SovaError integration (S122)
  - `src/tools/web.rs` and `src/tools/github.rs`: SovaError integration (S124, S125)
- **Production error handling**: Replaced `.unwrap()` calls with proper `.expect()` messages in:
  - `src/runtime/mod.rs`: 14 serialization unwraps replaced with helper function `json_pretty()` (S83)
  - `src/web.rs`: All production unwraps replaced (S71)
  - `src/sys.rs`: All production unwraps replaced (S75)
  - `src/main.rs` and `src/cmd/mod.rs`: Remaining production unwraps replaced (S87)
- **Test coverage improvements**: Increased from 32 to 169 tests total
  - Added `web.rs` unit tests (S78)
  - Added `local.rs` tests (S82)
  - Added `github.rs` integration tests (S79)
  - Fixed risky `as_array().unwrap()` in runtime (S80)
  - Added `compute.rs` unit tests (S66)
  - Added CLI parsing tests (S128)

### Fixed
- Clippy warnings in `compute.rs` and improved test coverage
- Stale test help text mismatch in config integration tests
- Dead `FatSkill` trait removed from `tools/mod.rs` (S58)

## [Unreleased]

### Added
- Integration test framework (S33)
- GitHub Actions CI/CD workflow (S36)
- CHANGELOG.md for version tracking (S37)

### Changed
- Improved error messages in web.rs and unified_search.rs (S29)

## [2.0.0] - 2026-04-22

### Added
- **Web scraping rewrite**: Complete rewrite of `src/tools/web.rs` using `reqwest` + `scraper` instead of headless_chrome
- **SearXNG integration**: Replaced DuckDuckGo search with SearXNG (port 8889) for better search capabilities
- **Vision 3-backend support**: Full support for three vision modes (see, ocr, agent) with distinct endpoints
  - `see` mode: localhost:8086 (Qwen3.5-2B)
  - `ocr` mode: localhost:8086 (same endpoint, different processing)
  - `agent` mode: localhost:8087
- **Configuration system**: New `config.rs` with endpoint configuration and `--config` flag support
  - JSON-based configuration file (`~/.config/sov-cli/config.toml`)
  - Runtime endpoint overrides for compute, vision, search, and more
- **Runtime dispatcher routes**: Added compute, vision, and huggingface routes to runtime dispatcher
- **Comprehensive test coverage**: 32+ unit tests covering all major components
  - compute.rs: 6 tests (arithmetic, logic, data processing, edge cases)
  - vision.rs: 3 tests (base64 encoding, payload building, mode mapping)
  - local.rs: 3 tests (file operations, URL detection)
  - shell.rs: 3 tests (execution, timeout, error handling)
  - github.rs: 3 tests (clone, mapping, filters)
  - search.rs: 3 tests (success, timeout, error handling)
  - web.rs: 4 tests (HTTP mocking, concurrent fetching, error handling)
  - unified_search.rs: 5 tests (search success, timeout, error propagation)
- **Documentation**:
  - README.md: Comprehensive project documentation
  - QUICKSTART.md: Practical examples and getting started guide (14KB)
  - INTEGRATION_TESTS.md: Integration test scenarios and plan (19KB)
  - ARCHITECTURE.md: CLI architecture diagrams and technical details (10KB)
  - CONTRIBUTING.md: Developer onboarding and contribution guidelines
- **Desktop feature gate**: Enigo and screenshots now behind optional `desktop` feature

### Changed
- **Search architecture**: Migrated from DuckDuckGo to SearXNG for more flexible search operations
- **Error handling**: Improved error messages with context and actionable suggestions
- **Code quality**: Zero clippy warnings, all code formatted with rustfmt
- **Build system**: Enhanced with proper feature flags and optional dependencies

### Fixed
- Clippy errors in local.rs:122 (logic bug) and compute.rs:176 (modern API usage)
- OCR endpoint configuration (corrected to localhost:8086)
- Stale DuckDuckGo and Chromium references throughout codebase
- Config system integration (wired into CLI dispatch in main.rs)

### Removed
- headless_chrome dependency (replaced with reqwest+scraper)
- Unused CLI options (--target, --output)
- Hardcoded port 8083 references

### Security
- Shell command execution now includes proper timeout handling (1 second default)
- Enhanced input validation for file operations and network requests

## [1.0.0] - Initial Release

### Added
- Initial sov-cli implementation
- Basic command structure (search, compute, vision, read, act, github)
- DuckDuckGo search integration
- Basic vision capabilities
- Local file reading
- Shell command execution
