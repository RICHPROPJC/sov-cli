# Roadmap — sov-cli Development

**Last Updated:** 2026-04-23
**Current Version:** v2.1.0
**Project Status:** Active Development

---

## Table of Contents

- [Overview](#overview)
- [v2.1.0 — Released (2026-04-23)](#v210--released-2026-04-23)
- [v2.2.0 — Planned (Q2 2026)](#v220--planned-q2-2026)
- [v3.0.0 — Long-term Vision (Q4 2026)](#v300---long-term-vision-q4-2026)
- [Community Feedback Integration](#community-feedback-integration)
- [Feature Proposal Process](#feature-proposal-process)
- [Timeline Estimates](#timeline-estimates)
- [Deprecated Features](#deprecated-features)
- [Migration Guides](#migration-guides)

---

## Overview

This roadmap outlines the planned development trajectory for **sov-cli**, the Universal Agent Adapter CLI. Our mission is to provide a unified, extensible command-line interface for interacting with AI/ML services, version control systems, and web automation tools.

### Development Principles

- **Modularity First:** Every feature is implemented as an independent tool module
- **Backward Compatibility:** We strive to maintain compatibility within major versions
- **Performance:** CLI operations should complete in <100ms for local operations
- **Security:** All external operations are opt-in with clear permission policies
- **Community Driven:** Feature prioritization is influenced by community feedback

---

## v2.1.0 — Released (2026-04-23)

**Status:** ✅ **STABLE RELEASE**

### Completed Features

#### Core CLI Enhancements
- ✅ `sov-cli version` subcommand with detailed build information
- ✅ `sov-cli config validate` for configuration verification
- ✅ `sov-cli doctor --verbose` for extended diagnostics
- ✅ `--quiet` flag for silent operation mode
- ✅ `--output` flag (json/text) for structured output
- ✅ Shell completion generation (bash/zsh/fish/elvish/powershell)

#### Tool Ecosystem
- ✅ **Web Tool:** Search, fetch, and extract web content
- ✅ **GitHub Tool:** Repository and issue automation
- ✅ **Hugging Face Tool:** Model discovery and download
- ✅ **Vision Tool:** Multi-backend image analysis (see/ocr/agent)
- ✅ **Compute Tool:** Local LLM inference with streaming support
- ✅ **Search Tool:** Unified search across multiple backends
- ✅ **Local Tool:** File system operations
- ✅ **Shell Tool:** Command execution with timeout handling

#### Infrastructure & Quality
- ✅ **241 integration tests** covering all core functionality
- ✅ **SovaError typed error system** for structured error handling
- ✅ **CI/CD pipeline** with GitHub Actions
- ✅ **ARM64 cross-compilation** support
- ✅ **Dual licensing** (MIT + Apache-2.0)
- ✅ **Comprehensive documentation** (Quickstart, API reference, examples)
- ✅ **Pre-commit hooks** for code quality (rustfmt, clippy)
- ✅ **Automated release script** with checksums

#### Documentation
- ✅ ARCHITECTURE.md — Technical architecture documentation
- ✅ TUTORIALS.md — Detailed usage tutorials for 7 real-world scenarios
- ✅ ADVANCED_CONFIG.md — Advanced configuration guide
- ✅ PERFORMANCE.md — Performance optimization guide
- ✅ CONTRIBUTING_GUIDE.md — Detailed contribution workflow
- ✅ COMPARISON.md — Comparison with similar tools
- ✅ RELEASE_NOTES_v2.1.0.md — Comprehensive release notes

### Release Statistics

| Metric | Value |
|--------|-------|
| Lines of Code | ~7,874 |
| Test Coverage | 241 tests (0 failures) |
| Module Count | 17 modules |
| Supported Platforms | Linux x86_64, Linux ARM64, macOS (universal) |
| Build Time | ~45s (release), ~8s (debug) |

---

## v2.2.0 — Planned (Q2 2026)

**Status:** 🚧 **UNDER DEVELOPMENT**
**Target Release:** 2026-06-15
**Focus:** Plugin System + MCP Protocol + Streaming Improvements

### Planned Features

#### 1. Plugin System (Priority: HIGH)

**Goal:** Enable third-party tool extensions without modifying core codebase.

**Components:**
- Plugin API definition with tool registration interface
- Dynamic loading via WebAssembly (WASM) or native shared libraries
- Plugin discovery from `~/.sov-cli/plugins/` directory
- Sandboxed execution environment for security
- Plugin manifest format (JSON schema)

**Example Plugin API:**
```rust
pub trait PluginTool {
    fn name(&self) -> &str;
    fn schema(&self) -> Value;
    fn execute(&self, args: Value) -> Result<Value, SovaError>;
}
```

**Use Cases:**
- Custom API integrations (e.g., Jira, Slack)
- Proprietary model providers
- Industry-specific data processors

#### 2. MCP (Model Context Protocol) Support (Priority: HIGH)

**Goal:** Integrate with the Anthropic MCP protocol for standardized model communication.

**Components:**
- MCP client implementation
- MCP server mode for sov-cli as a provider
- Tool/schema translation between MCP and sov-cli formats
- Bi-directional streaming support
- MCP resource discovery

**Benefits:**
- Interoperability with MCP-compatible tools (Claude Desktop, Cursor)
- Standardized prompt management
- Shared tool ecosystem

#### 3. Streaming Improvements (Priority: MEDIUM)

**Goal:** Enhance real-time output for all streaming-capable tools.

**Enhancements:**
- Unified streaming interface across compute, web, and vision tools
- Progress indicators for long-running operations
- Cancellation token propagation
- Buffered streaming with configurable chunk sizes
- ANSI color support in streaming output

**API Preview:**
```bash
# Enhanced streaming with progress
sov-cli compute generate "long prompt" \
  --stream --progress --chunk-size 512
```

#### 4. Configuration Enhancements (Priority: LOW)

**Improvements:**
- Profile-based configuration (dev, staging, production)
- Configuration file inheritance
- Environment variable expansion in config
- Configuration validation with detailed error messages

**Example:**
```toml
[profile.production]
provider = "anthropic"
model = "claude-3-5-sonnet-20241022"

[profile.dev]
provider = "ollama"
model = "llama3.2:3b"
```

### v2.2.0 Feature Matrix

| Feature | Status | Complexity | Impact |
|---------|--------|------------|--------|
| Plugin System | 🚧 In Design | High | High |
| MCP Protocol | 📋 Planned | Medium | High |
| Streaming 2.0 | 📋 Planned | Medium | Medium |
| Config Profiles | 📋 Planned | Low | Medium |

---

## v3.0.0 — Long-term Vision (Q4 2026)

**Status:** 🔮 **CONCEPTUAL**
**Target Release:** 2026-12-01
**Focus:** Distributed Agent Orchestration + WASM Sandbox + GUI

### Vision Statement

Transform sov-cli from a CLI tool into a **distributed agent orchestration platform** with both CLI and GUI interfaces, enabling multi-agent workflows across distributed systems.

### Major Features

#### 1. Distributed Agent Orchestration

**Goal:** Enable multiple sov-cli instances to collaborate on complex tasks.

**Components:**
- Agent discovery protocol (mDNS + distributed hash table)
- Task distribution with load balancing
- Agent communication via message passing
- Fault tolerance and recovery
- Distributed state management

**Architecture:**
```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   Agent A   │────▶│   Agent B   │────▶│   Agent C   │
│  (Vision)   │     │  (Compute)  │     │  (GitHub)   │
└─────────────┘     └─────────────┘     └─────────────┘
       │                   │                   │
       └───────────────────┼───────────────────┘
                           ▼
                  ┌─────────────────┐
                  │  Orchestrator   │
                  │  (sov-cli hub)  │
                  └─────────────────┘
```

**Use Cases:**
- Parallel image processing across multiple machines
- Distributed code analysis for large repositories
- Multi-region web scraping

#### 2. WASM Plugin Sandbox

**Goal:** Secure, cross-platform plugin execution via WebAssembly.

**Components:**
- WASI (WebAssembly System Interface) implementation
- Capability-based security model
- Plugin marketplace integration
- Hot-reloading of plugins
- WebAssembly compilation service for plugin authors

**Security Model:**
```
Plugin Request
      │
      ▼
┌─────────────┐
│ Capability  │ ◀─── Policy Check
│  Check      │
└─────────────┘
      │
      ▼
┌─────────────┐
│   WASM      │
│  Execution  │
└─────────────┘
      │
      ▼
┌─────────────┐
│  Resource   │
│  Limiting   │
└─────────────┘
```

#### 3. GUI Interface

**Goal:** Provide a visual interface for sov-cli workflows.

**Components:**
- Web-based UI (Tauri + React/Svelte)
- Workflow designer (drag-and-drop tool composition)
- Real-time output visualization
- Configuration editor with validation
- Agent swarm visualization

**Technology Stack:**
- **Frontend:** React/Svelte with Tailwind CSS
- **Desktop Shell:** Tauri (Rust + WebView)
- **State Management:** Zustand/Redux
- **Charts:** D3.js / Chart.js for metrics

#### 4. Advanced Observability

**Goal:** Production-grade monitoring and debugging.

**Components:**
- Distributed tracing (OpenTelemetry)
- Metrics export (Prometheus format)
- Structured logging with log levels
- Performance profiling integration
- Debug dashboard

**Metrics Preview:**
```bash
sov-cli metrics --format prometheus
# Output:
sov_cli_command_duration_seconds{command="compute"} 0.234
sov_cli_active_agents{region="us-west"} 12
sov_cli_tool_invocations_total{tool="vision","backend="see"} 1450
```

### v3.0.0 Feature Matrix

| Feature | Status | Complexity | Impact | Deprecation Risk |
|---------|--------|------------|--------|------------------|
| Distributed Orchestration | 🔮 Conceptual | Very High | Very High | Low |
| WASM Sandbox | 🔮 Conceptual | High | High | Medium |
| GUI Interface | 🔮 Conceptual | Medium | Medium | None |
| Observability | 🔮 Conceptual | Medium | High | None |

---

## Community Feedback Integration

### Feedback Channels

We actively solicit and incorporate community feedback through:

1. **GitHub Issues:** Feature requests and bug reports
2. **GitHub Discussions:** Design discussions and RFCs
3. **Quarterly Surveys:** Sent to project subscribers
4. **RFC Process:** For major features (see below)

### RFC (Request for Comments) Process

For features that significantly impact the project architecture or user experience, we follow an RFC process:

1. **Proposal:** Community member or maintainer drafts an RFC
2. **Discussion:** 2-week discussion period on GitHub Discussions
3. **Revision:** Proposal is refined based on feedback
4. **Approval:** Maintainers vote on the RFC (requires 2/3 majority)
5. **Implementation:** Assigned to a milestone and tracked in KANBOARD

**Active RFCs:** None at this time

**Recently Accepted RFCs:**
- RFC-001: Plugin System Architecture (Accepted 2026-04-15)

---

## Feature Proposal Process

### How to Propose a Feature

1. **Search Existing Issues:** Check if your idea has already been proposed
2. **Create GitHub Issue:** Use the "Feature Request" template
3. **Provide Context:** Include:
   - Use case and motivation
   - Proposed implementation approach
   - Alternative solutions considered
   - Impact on existing functionality
4. **Tag appropriately:** Use labels like `enhancement`, `discussion`, `good first issue`

### Feature Prioritization Criteria

Features are prioritized based on:

| Criterion | Weight | Description |
|-----------|--------|-------------|
| Community Demand | 30% | Number of 👍 reactions on issue |
| Strategic Alignment | 25% | Alignment with project vision |
| Implementation Cost | 20% | Development time and complexity |
| Maintenance Impact | 15% | Ongoing maintenance burden |
| Dependencies | 10% | External dependencies and risks |

### Feature Labels

- **🚀 `enhancement`**: New feature or capability
- **🔧 `bug`**: Fix for incorrect behavior
- **📚 `documentation`**: Documentation improvements
- **⚡ `performance`:** Performance optimizations
- **🔒 `security`**: Security-related changes
- **💥 `breaking`**: Breaking changes (requires major version bump)

---

## Timeline Estimates

### Quarterly Release Schedule

| Quarter | Version | Focus | Status |
|---------|---------|-------|--------|
| Q2 2026 | v2.2.0 | Plugin System + MCP Protocol | 🚧 Planned |
| Q3 2026 | v2.3.0 | Performance + Stability | 📋 Planned |
| Q4 2026 | v3.0.0 | Distributed Orchestration + GUI | 🔮 Conceptual |
| Q1 2027 | v3.1.0 | WASM Sandbox + Marketplace | 📋 Planned |

### Milestone Tracking

Each release is tracked via GitHub Milestones:

- **v2.2.0 Milestone:** [github.com/sov-matrix/sov-cli/milestone/2](https://github.com/sov-matrix/sov-cli/milestone/2)
- **v2.3.0 Milestone:** Not yet created

### Release Criteria

A version is considered "release-ready" when:

1. ✅ All planned features are implemented
2. ✅ Test coverage >85% for new code
3. ✅ No critical or high-severity bugs open
4. ✅ Documentation updated
5. ✅ CHANGELOG.md updated
6. ✅ Release notes drafted
7. ✅ All CI/CD tests passing
8. ✅ Smoke tests on all platforms pass

---

## Deprecated Features

### Currently Deprecated

**None** — sov-cli v2.1.0 has no deprecated features.

### Deprecation Policy

Features are deprecated following this process:

1. **Announcement:** Deprecation notice in release notes
2. **Grace Period:** Minimum 2 minor versions before removal
3. **Warnings:** Runtime warnings when deprecated feature is used
4. **Migration Guide:** Documentation for migrating to replacement
5. **Removal:** Feature removed in next major version

### Upcoming Deprecations

**Planned for v3.0.0:**

- **Legacy config format:** TOML format will remain, but some top-level keys may be reorganized
- **Direct tool invocation:** `sov-cli <tool>` may be replaced with `sov-cli tools run <tool>` for consistency

---

## Migration Guides

### v2.0 → v2.1.0

**Breaking Changes:** None

**Recommended Actions:**
```bash
# 1. Update to latest version
cargo install sov-cli --version 2.1.0

# 2. Verify installation
sov-cli doctor

# 3. Enable shell completions (new feature)
sov-cli completions bash > ~/.local/share/bash-completion/completions/sov-cli

# 4. Validate config (new feature)
sov-cli config validate
```

### v2.1.0 → v2.2.0 (Upcoming)

**Potential Breaking Changes:**
- Plugin system may introduce new config sections
- MCP protocol support may change some tool behaviors

**Migration Preview:**
```toml
# New config sections for v2.2.0 (optional)
[plugins]
enabled = true
directory = "~/.sov-cli/plugins"

[mcp]
enabled = false
server_url = "http://localhost:8080"
```

### v2.x → v3.0.0 (Future)

**Expected Breaking Changes:**
- Distributed orchestration may require config restructuring
- WASM sandbox may change plugin loading mechanism
- Some legacy CLI flags may be removed

---

## How to Contribute

We welcome contributions from the community! See [CONTRIBUTING.md](../CONTRIBUTING.md) for details.

### Good First Issues

Look for issues labeled `good first issue` for beginner-friendly tasks.

### Contributor Recognition

Contributors are recognized in:
- RELEASE_NOTES for each version
- CONTRIBUTORS.md file
- Release blog posts (for significant contributions)

---

## Contact & Support

- **GitHub:** [github.com/sov-matrix/sov-cli](https://github.com/sov-matrix/sov-cli)
- **Issues:** [github.com/sov-matrix/sov-cli/issues](https://github.com/sov-matrix/sov-cli/issues)
- **Discussions:** [github.com/sov-matrix/sov-cli/discussions](https://github.com/sov-matrix/sov-cli/discussions)
- **Email:** support@sov-matrix.dev

---

**This roadmap is a living document and will be updated as the project evolves.**
**Last reviewed by:** Project Maintainers
**Next review date:** 2026-05-23

