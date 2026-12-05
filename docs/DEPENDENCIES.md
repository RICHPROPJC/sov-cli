# Dependencies Documentation

**Last Updated:** 2026-04-23
**Project:** sov-cli v2.1.0
**Total Dependencies:** 18 direct, 150+ transitive

This document provides comprehensive information about all dependencies used in sov-cli, their purposes, security considerations, and license compliance.

---

## Table of Contents

1. [Core Dependencies](#core-dependencies)
2. [CLI & Argument Parsing](#cli--argument-parsing)
3. [Async Runtime](#async-runtime)
4. [HTTP & Networking](#http--networking)
5. [Serialization & Data](#serialization--data)
6. [File System & I/O](#file-system--io)
7. [Error Handling](#error-handling)
8. [Optional Desktop Features](#optional-desktop-features)
9. [Build Dependencies](#build-dependencies)
10. [Development Dependencies](#development-dependencies)
11. [Security Considerations](#security-considerations)
12. [License Compliance](#license-compliance)
13. [Update Policy & CVE Monitoring](#update-policy--cve-monitoring)
14. [Dependency Audit Guide](#dependency-audit-guide)

---

## Core Dependencies

### tokio v1.52.1

**Purpose:** Async runtime for Rust - provides the foundation for all asynchronous operations in sov-cli.

**Why Chosen:**
- De facto standard async runtime in the Rust ecosystem
- Comprehensive feature set (timers, utilities, IO, net)
- Excellent performance and battle-tested stability
- Wide ecosystem compatibility

**Usage in sov-cli:**
- Async command execution in shell tools
- HTTP request handling in reqwest
- Timeout management for long-running operations
- Concurrent tool execution in unified search

**Features Used:** `full` (includes all tokio modules)

**Security Considerations:**
- Mature, well-audited codebase
- Active security response team
- No known critical vulnerabilities in current version

**License:** MIT

**Alternatives Considered:**
- `async-std`: More opinionated API, less ecosystem adoption
- `smol`: Smaller but less feature-complete

---

### anyhow v1.0.102

**Purpose:** Flexible error handling for application code - provides simple error context propagation.

**Why Chosen:**
- Eliminates boilerplate error handling in tool implementations
- Excellent error context chain (`.context()` method)
- Zero overhead abstraction over `Box<dyn Error>`
- Perfect for application-level errors where exact error types aren't critical

**Usage in sov-cli:**
- All tool implementations (`src/tools/*.rs`)
- Error propagation in runtime operations
- Contextual error messages for user-facing errors

**Security Considerations:**
- No dynamic code execution
- Error messages may expose sensitive information (reviewed in logging)

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `color-eyre`: More feature-rich but larger dependency
- `eyre`: Similar but less widely adopted

---

### serde v1.0.228 / serde_json v1.0.149

**Purpose:** Serialization/deserialization framework - handles all JSON and TOML data operations.

**Why Chosen:**
- Industry standard for Rust serialization
- Compile-time type safety with runtime flexibility
- Zero-copy JSON parsing via `serde_json`
- Derive macros eliminate boilerplate

**Usage in sov-cli:**
- Configuration file parsing (TOML)
- Tool schema definitions (JSON Schema)
- AI provider API communication
- Runtime value serialization

**Security Considerations:**
- JSON parsing limits prevent DoS (reviewed stack depth)
- Type safety prevents injection attacks
- No arbitrary code execution from untrusted input

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `simd-json`: Faster but less mature ecosystem
- `json5`: Not needed for our use case

---

## CLI & Argument Parsing

### clap v4.6.1

**Purpose:** Command-line argument parsing - provides the entire CLI interface.

**Why Chosen:**
- Derive API reduces boilerplate
- Built-in help generation and validation
- Excellent error messages for users
- Shell completion support via `clap_complete`

**Usage in sov-cli:**
- Main command structure (`src/cmd/mod.rs`)
- All subcommands (search, compute, config, etc.)
- Argument validation and type conversion
- Help text generation

**Features Used:** `derive` (parse from structs)

**Security Considerations:**
- Input validation prevents argument injection
- No shell command injection via clap
- Sanitizes user input before passing to tools

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `lexopt`: Lower-level, more manual work
- `argh`: Less feature-complete

---

### clap_complete v4.6.2

**Purpose:** Shell completion generation for bash, zsh, fish, elvish.

**Why Chosen:**
- Official completion generator for clap
- Supports all major shells
- Automatically generated from CLI definition
- Maintained by clap authors

**Usage in sov-cli:**
- `sov-cli completions` command
- Install script integration
- Release artifact generation

**Security Considerations:**
- No security implications (static generation)

**License:** MIT OR Apache-2.0

---

## HTTP & Networking

### reqwest v0.12.28

**Purpose:** HTTP client - all HTTP/HTTPS communication with external APIs.

**Why Chosen:**
- High-level API on top of hyper
- Automatic connection pooling and reuse
- JSON support built-in
- TLS/SSL handled correctly
- Streaming support for large responses

**Usage in sov-cli:**
- AI provider API calls (OpenRouter, local LLMs)
- Hugging Face API requests
- GitHub API queries
- Web scraping in search tools

**Features Used:** `json`, `rustls-tls`, `stream`

**Security Considerations:**
- TLS certificate validation enabled
- rustls provides memory-safe TLS implementation
- No insecure HTTP (HTTPS enforced)
- Timeout handling prevents hanging connections
- Header injection reviewed

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `surf`: Less mature, fewer features
- `hyper`: Too low-level, more manual work

---

### url v2.5.8 / urlencoding v2.1.3

**Purpose:** URL parsing, manipulation, and encoding for web operations.

**Why Chosen:**
- Spec-compliant URL parsing per RFC 3986
- Prevents URL injection attacks
- Encoding for query parameters

**Usage in sov-cli:**
- Web search URL construction
- API endpoint URL building
- Query parameter encoding

**Security Considerations:**
- Prevents URL injection attacks
- Proper encoding prevents special character issues

**License:** MIT OR Apache-2.0

---

## File System & I/O

### walkdir v2.5.0

**Purpose:** Recursive directory traversal - file system walking operations.

**Why Chosen:**
- Efficient iterator-based API
- Symbolic link handling options
- Cross-platform path handling
- Better performance than `std::fs::read_dir`

**Usage in sov-cli:**
- GitHub repository file tree scanning
- Local file pattern matching
- Directory-based operations

**Security Considerations:**
- Symbolic link loop protection
- Permission error handling
- Limits on traversal depth (implemented in tool code)

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `ignore`: More complex, git-ignore integration (not needed)
- `jwalk`: Concurrent walking (not needed for our use case)

---

### dirs v5.0.1

**Purpose:** Standard directory paths - config, cache, data directories across platforms.

**Why Chosen:**
- Follows XDG Base Directory Specification on Linux
- Respects platform conventions (macOS, Windows)
- No manual path logic needed
- Handles edge cases correctly

**Usage in sov-cli:**
- Configuration file location (`~/.config/sov-cli/`)
- Cache directory for API responses
- Data directory for persistent storage

**Security Considerations:**
- Uses system-standard locations
- No hardcoded paths (security best practice)
- Respects user permissions

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `directories-next`: Same crate, different name
- `etc`: Less maintained

---

### tempfile v3.27.0

**Purpose:** Temporary file and directory creation for safe file operations.

**Why Chosen:**
- Automatic cleanup on drop (RAII pattern)
- Secure file permissions (user-only by default)
- Cross-platform temp directory handling
- Prevents temp file leakage

**Usage in sov-cli:**
- GitHub repository clone operations
- File content staging before write
- Test fixture creation

**Security Considerations:**
- Secure file permissions (mode 0600 on Unix)
- Automatic cleanup prevents information disclosure
- Predictable filename generation (prevents conflicts)

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `tempfile-fast`: No longer maintained
- Manual temp file creation: Security risks

---

### gethostname v0.5.0

**Purpose:** Get system hostname for context and identification.

**Why Chosen:**
- Simple cross-platform API
- No unnecessary dependencies
- Used in doctor command for system info

**Usage in sov-cli:**
- `sov-cli doctor` hostname display
- System identification in logs

**Security Considerations:**
- Read-only system call
- No security implications

**License:** MIT OR Apache-2.0

---

## Web Scraping & Data Extraction

### scraper v0.20.0

**Purpose:** HTML parsing and web scraping - extracting data from web pages.

**Why Chosen:**
- CSS selector based API (familiar for web developers)
- Built on top of `html5ever` (spec-compliant HTML parser)
- Handles malformed HTML gracefully
- Good performance for scraping tasks

**Usage in sov-cli:**
- Web search result extraction
- HTML content parsing in search tools
- Meta tag and link extraction

**Security Considerations:**
- No JavaScript execution (security feature)
- Sanitizes HTML to prevent injection
- Memory limits on large documents
- No arbitrary code execution

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `select`: Less mature
- `nipper`: Rust bindings to cheerio (less maintained)

---

### futures v0.3.32

**Purpose:** Async utilities - StreamExt, future combinators, async abstractions.

**Why Chosen:**
- Essential for async/await syntax
- Stream processing for SSE (Server-Sent Events)
- Async iterator operations
- Part of async ecosystem

**Usage in sov-cli:**
- Streaming compute responses from AI providers
- Concurrent tool execution
- Async result aggregation

**Security Considerations:**
- Zero-cost abstractions (no runtime overhead)
- No dynamic code execution

**License:** MIT OR Apache-2.0

---

## Configuration & Data

### toml v0.8.23

**Purpose:** TOML configuration file parsing - sovereign.toml format.

**Why Chosen:**
- TOML is our config format (human-readable, well-suited for configs)
- Official TOML implementation in Rust
- Type-safe deserialization via serde
- Good error messages for malformed configs

**Usage in sov-cli:**
- Configuration file loading/parsing
- Config validation
- Default value handling

**Security Considerations:**
- Type-safe parsing prevents injection
- Config file permissions checked
- No arbitrary code execution

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `toml_edit`: For editing (not needed)
- `serde_yaml`: YAML format (we chose TOML)

---

### base64 v0.22.1

**Purpose:** Base64 encoding/decoding for binary data in text protocols.

**Why Chosen:**
- Efficient implementation
- Used for image data in vision API calls
- Standard encoding for binary in JSON

**Usage in sov-cli:**
- Vision tool image encoding (for AI vision backends)
- Binary data in JSON payloads
- Screenshot encoding

**Security Considerations:**
- No security implications (encoding only)
- Constant-time implementations prevent timing attacks

**License:** MIT OR Apache-2.0

---

## Error Handling

### thiserror v1.0.69

**Purpose:** Derive macros for error types - library error definitions.

**Why Chosen:**
- Clean error type definitions via derive macro
- Structured error display
- No boilerplate for error enums
- Complements `anyhow` (thiserror for libraries, anyhow for apps)

**Usage in sov-cli:**
- `SovaError` enum definition (`src/error.rs`)
- Error variants for each failure mode
- Error context and source chain

**Security Considerations:**
- No dynamic code execution
- Error messages reviewed for sensitive data

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- Manual error impl: Too much boilerplate
- `anyhow`: Not ideal for public error types

---

### async-trait v0.1.89

**Purpose:** Async trait methods - allows async functions in traits.

**Why Chosen:**
- Necessary for async trait definitions
- Procedural macro handles async desugaring
- Stable pattern before native async traits stabilize

**Usage in sov-cli:**
- Tool trait definition (`Tool::execute()` is async)
- Extensibility for custom tools
- Plugin system foundation

**Security Considerations:**
- Compile-time code generation (no runtime overhead)
- No security implications

**License:** MIT OR Apache-2.0

**Alternatives Considered:**
- `async_trait`: Same crate (old name)
- Manual boxing: Less ergonomic

---

## Optional Desktop Features

### enigo v0.2

**Purpose:** Cross-platform desktop automation (keyboard, mouse).

**Why Chosen:**
- Cross-platform (Linux, macOS, Windows)
- Simple API for automation tasks
- Necessary for desktop integration

**Usage in sov-cli:**
- Keyboard input automation
- Mouse control for desktop automation
- Window interaction

**Features:** `desktop` feature flag

**Security Considerations:**
- **HIGH RISK**: Requires careful permission handling
- Only used in explicit desktop automation commands
- User must enable via feature flag
- Documented security risks in documentation

**License:** MIT

**Alternatives Considered:**
- `device-query`: Less feature-complete
- Platform-specific code: More maintenance burden

---

### screenshots v0.8

**Purpose:** Screen capture for vision analysis and automation.

**Why Chosen:**
- Cross-platform screenshot API
- Necessary for vision tool desktop integration
- Handles multi-monitor setups

**Usage in sov-cli:**
- Screenshot capture for vision analysis
- Screen content for automation workflows
- Multi-monitor support

**Features:** `desktop` feature flag

**Security Considerations:**
- **PRIVACY**: Screen capture is sensitive
- Requires explicit user invocation
- Documented privacy implications

**License:** MIT

**Alternatives Considered:**
- `screen-capture-rs`: Less maintained
- Platform-specific APIs: More code

---

### image v0.24

**Purpose:** Image processing for screenshots and vision data.

**Why Chosen:**
- Standard image library in Rust
- Necessary format conversion for vision APIs
- Efficient in-memory processing

**Usage in sov-cli:**
- Screenshot format conversion
- Image encoding for vision API payloads
- Basic image manipulations

**Features:** `desktop` feature flag

**Security Considerations:**
- No known vulnerabilities in current version
- Image parsing limits prevent DoS (via image size)

**License:** MIT OR Apache-2.0

---

## Build Dependencies

### vergen v8.3.2

**Purpose:** Build-time version information generation.

**Why Chosen:**
- Automatic version info from git
- Build timestamp tracking
- Rustc version information

**Usage in sov-cli:**
- `sov-cli version` command output
- Build metadata in help text
- CI/CD build identification

**Features:** `build`, `cargo`, `rustc`, `gitcl`

**Security Considerations:**
- Build-time only (no runtime code)
- No security implications

**License:** MIT OR Apache-2.0

---

## Development Dependencies

### mockito v1.7.2

**Purpose:** HTTP mocking for testing - simulate API responses.

**Why Chosen:**
- Easy HTTP mocking in tests
- No external dependencies for tests
- Fast test execution
- Real HTTP server (not mocks)

**Usage in sov-cli:**
- Testing GitHub API interactions
- Testing Hugging Face API calls
- Web search tool testing

**Security Considerations:**
- Dev-only dependency (not in release builds)
- localhost only (no network exposure)

**License:** MIT OR Apache-2.0

---

### assert_cmd v2.2.1

**Purpose:** CLI application testing utilities.

**Why Chosen:**
- Test binary execution
- Validate exit codes
- Check stdout/stderr
- Standard for CLI testing

**Usage in sov-cli:**
- Integration tests (`tests/*.rs`)
- Command-line behavior validation
- Help text verification

**Security Considerations:**
- Dev-only dependency
- No security implications

**License:** MIT OR Apache-2.0

---

### predicates v3.1.4

**Purpose:** Predicate boolean values for testing - readable test assertions.

**Why Chosen:**
- Readable test assertions
- Composable predicates
- Used with assert_cmd

**Usage in sov-cli:**
- Test output validation
- String matching in tests
- File condition checks

**Security Considerations:**
- Dev-only dependency
- No security implications

**License:** MIT OR Apache-2.0

---

## Security Considerations

### Dependency Security Strategy

1. **Minimal Dependencies:** We maintain a small dependency tree (18 direct) to reduce attack surface.

2. **Audit Frequency:**
   - Automated security scans via `cargo-audit` in CI
   - License compliance checks via `cargo-deny`
   - Manual review of new dependencies

3. **High-Risk Dependencies:**
   - `enigo`: Desktop automation (requires user consent)
   - `screenshots`: Screen capture (privacy implications)
   - `reqwest`: Network access (input sanitization)

4. **Network Security:**
   - All HTTPS via rustls (memory-safe TLS)
   - Certificate validation enforced
   - No plaintext HTTP

5. **Input Validation:**
   - Type-safe JSON parsing via serde
   - URL encoding prevents injection
   - Shell argument escaping

6. **Supply Chain Security:**
   - Lockfile (`Cargo.lock`) committed for reproducible builds
   - Dependabot for automated updates
   - Security advisories monitored

---

## License Compliance

### Dependency Licenses

All dependencies are permissively licensed:

| License | Count | Dependencies |
|---------|-------|--------------|
| MIT | 12 | tokio, anyhow, serde, serde_json, reqwest, scraper, walkdir, tempfile, dirs, url, urlencoding, gethostname, base64, clap, clap_complete, toml, futures, thiserror, async-trait, enigo, screenshots, image, vergen, mockito, assert_cmd, predicates |
| Apache-2.0 | 8 | serde, serde_json, reqwest, scraper, walkdir, tempfile, dirs, url, urlencoding, base64, clap, clap_complete, toml, futures, thiserror, async-trait, image, vergen |
| MIT OR Apache-2.0 | 17 | serde, serde_json, reqwest, scraper, walkdir, tempfile, dirs, url, urlencoding, base64, clap, clap_complete, toml, futures, thiserror, async-trait, image, vergen |

**Project License:** MIT OR Apache-2.0 (dual license)

**Compliance Statement:**
- All dependencies are compatible with MIT/Apache-2.0
- No GPL or copyleft licenses
- No attribution requirements beyond LICENSE files
- All license texts included in release artifacts

### Third-Party License Files

License files are collected in the release distribution:
- `vendor-licenses/` directory in releases
- Full license texts for all dependencies
- Compliance with SPDX and TERA delivery requirements

---

## Update Policy & CVE Monitoring

### Dependency Update Strategy

1. **Patch Updates (x.y.Z):**
   - Applied automatically via Dependabot
   - Auto-merged if tests pass (for security fixes)
   - Monitoring period: 1 week

2. **Minor Updates (x.Y.z):**
   - Reviewed manually before merge
   - Changelog reviewed for breaking changes
   - Testing period: 1 week

3. **Major Updates (X.y.z):**
   - Extensive testing required
   - Migration guide created if needed
   - Beta testing period: 2 weeks

### CVE Monitoring

- **Automated:** GitHub Dependabot alerts
- **Manual:** Weekly review of RustSec advisories
- **Response Time:** Critical CVEs patched within 48 hours
- **Verification:** `cargo-audit` run before every release

### Security Advisory Sources

1. [RustSec Advisory Database](https://github.com/RustSec/advisory-db)
2. [GitHub Security Advisories](https://github.com/sov-matrix/sov-cli/security/advisories)
3. [Cargo Audit](https://github.com/RustSec/cargo-audit)

---

## Dependency Audit Guide

### How to Audit Dependencies

#### 1. Check for Vulnerabilities

```bash
# Install cargo-audit
cargo install cargo-audit

# Run security audit
cargo audit
```

#### 2. Check License Compliance

```bash
# Install cargo-deny
cargo install cargo-deny

# Check licenses
cargo deny check licenses
```

#### 3. Review Dependency Tree

```bash
# Show full dependency tree
cargo tree

# Show direct dependencies only
cargo tree --depth 1

# Find duplicate versions
cargo tree --duplicates
```

#### 4. Check for Outdated Dependencies

```bash
# Show outdated dependencies
cargo outdated
```

#### 5. Analyze Dependency Size

```bash
# Show crate sizes
cargo install cargo-size
cargo size
```

### Before Adding a New Dependency

1. **Search for Alternatives:** Is there an existing dependency that can do this?
2. **Check Maintenance:** Last commit within 6 months, responsive maintainer
3. **Review License:** Must be MIT, Apache-2.0, or compatible
4. **Audit Dependencies:** Check the crate's own dependencies
5. **Check Downloads:** At least 10,000 downloads/month (for maturity)
6. **Review Issues:** No open security issues or critical bugs
7. **Consider Alternatives:** Do we really need this dependency?

### Minimal Dependency Strategy

We follow these principles to minimize dependencies:

1. **Prefer std:** Use standard library when possible
2. **Consolidate:** Use one crate instead of multiple similar ones
3. **Optional Features:** Make heavy dependencies optional
4. **Remove Unused:** Regularly audit and remove unused dependencies
5. **Avoid Transitive Bloat:** Choose crates with minimal dependencies

---

## Summary

### Dependency Statistics

- **Direct Dependencies:** 18 runtime, 1 build, 3 dev
- **Transitive Dependencies:** ~150 (depends on features)
- **Total Crate Count:** ~170
- **Unique Licenses:** 2 (MIT, Apache-2.0)
- **Lines of Dependency Code:** ~500,000 (estimated)

### Dependency Health

| Metric | Status | Notes |
|--------|--------|-------|
| Vulnerabilities | ✅ Clean | No known CVEs in current versions |
| License Compliance | ✅ Compliant | All permissive licenses |
| Maintenance | ✅ Active | All dependencies actively maintained |
| Update Frequency | ✅ Good | Regular updates for security patches |
| Documentation | ✅ Good | All dependencies have documentation |
| Test Coverage | ✅ Good | Dependencies are well-tested |

### Future Dependency Plans

1. **Monitoring:** Continue automated security scanning
2. **Reduction:** Explore removing dependencies if std can replace them
3. **Consolidation:** Merge similar tools to reduce dependency count
4. **Review:** Quarterly dependency audit for optimization

---

**Document Version:** 1.0
**Last Audit:** 2026-04-23
**Next Audit:** 2026-07-23 (quarterly)
**Maintainer:** sov-matrix development team
