# Migration Guide: v2.0.x → v2.1.0

This guide helps you upgrade from sov-cli v2.0.x to v2.1.0. It covers breaking changes, new features, deprecated features, and configuration changes.

## Table of Contents

1. [Overview](#overview)
2. [Breaking Changes](#breaking-changes)
3. [New Features](#new-features)
4. [Configuration Changes](#configuration-changes)
5. [CLI Flag Changes](#cli-flag-changes)
6. [API Changes](#api-changes)
7. [Migration Checklist](#migration-checklist)
8. [Troubleshooting](#troubleshooting)

---

## Overview

**Version:** 2.1.0 (Released: 2026-04-23)

**Key Changes:**
- Enhanced error handling with structured `SovaError` types
- New commands: `version`, `doctor --verbose`, `config validate`, `tools list`, `completion`
- Config persistence with `--key`/`--value` and `--delete` options
- Output format control with `--output` flag
- Performance optimizations (LTO+strip in release builds)
- Expanded test coverage (32 → 241 tests)

**Upgrade Path:** This is a minor version upgrade with **no breaking changes** to the command structure. All existing v2.0.x commands continue to work unchanged.

---

## Breaking Changes

### None

There are **no breaking changes** in v2.1.0. All existing commands and configuration files from v2.0.x are fully compatible.

### Internal Changes (API Integrators)

If you're integrating sov-cli as a library (`sov-cli` crate), note these internal changes:

- **Error Types:** All modules now use `SovaError` instead of `anyhow::Error`
  - Old: `anyhow::anyhow!("message")`
  - New: `SovaError::ToolError { tool: "name", message: "desc" }`

- **Module Re-exports:** Some internal modules have been reorganized for better documentation
  - `src/tools/mod.rs` now exports all tool schemas consistently
  - `src/runtime/mod.rs` uses `json_pretty()` helper for serialization

These changes affect library consumers only. CLI users are unaffected.

---

## New Features

### 1. `sov-cli version` Subcommand

Displays detailed build information including version, git commit, build date, and Rust toolchain version.

**Before (v2.0.x):**
```bash
# No version command available
sov-cli --version  # Only showed "sov-cli 2.0.0"
```

**After (v2.1.0):**
```bash
$ sov-cli version
sov-cli 2.1.0
git: 2.1.0-0-g2487fa2
built: 2026-04-23T12:34:56.789Z
target: x86_64-unknown-linux-gnu
```

**Migration:** No action needed. This is a new command.

### 2. `sov-cli doctor --verbose` Flag

Enhanced health check with detailed diagnostic information.

**Before (v2.0.x):**
```bash
$ sov-cli doctor
{"compute": {"status": "UP"}, "searxng": {"status": "UP"}, ...}
```

**After (v2.1.0):**
```bash
$ sov-cli doctor --verbose
Config file: /home/user/.config/sov-cli/sovereign.toml
Configured endpoints:
  - SearXNG: http://localhost:8889
  - Compute: http://localhost:8083
  - Vision See: http://localhost:8086
  - Vision OCR: http://localhost:8086
  - Vision Agent: http://localhost:8087
Feature flags:
  - desktop: yes
Binary version: 2.1.0
{"compute": {"status": "UP", ...}, ...}
```

**Migration:** No action needed. Existing `sov-cli doctor` continues to work without `--verbose`.

### 3. `sov-cli config validate` Subcommand

Validates configuration values and reports errors.

**Usage:**
```bash
$ sov-cli config validate
Config is valid ✓
```

**Migration:** No action needed. This is a new command.

### 4. Config Save/Set/Delete

Runtime configuration persistence with `--key`/`--value` flags for modifying config values, and `--delete` for removing keys.

**Before (v2.0.x):**
```bash
# Config was view-only
$ sov-cli config
{"search_url": "http://localhost:8889", ...}
```

**After (v2.1.0):**
```bash
# Set a config value
$ sov-cli config --key compute_port --value 8084
{"status": "config_updated", "key": "compute_port", "value": "8084"}

# Delete a config value
$ sov-cli config --delete compute_port
{"deleted": "compute_port"}

# View config (unchanged)
$ sov-cli config
{"search_url": "http://localhost:8889", ...}
```

**Migration:** No action needed. Existing `sov-cli config` (without flags) continues to work unchanged.

### 5. `sov-cli tools list` Command

Lists all available tools with their descriptions and schemas.

**Usage:**
```bash
$ sov-cli tools list
{
  "tools": [
    {
      "name": "search",
      "description": "Search the web via local SearXNG",
      "schema": {...}
    },
    ...
  ]
}
```

**Migration:** No action needed. This is a new command.

### 6. Shell Completion Generation

`completion` subcommand with support for bash, zsh, fish, elvish, and powershell.

**Usage:**
```bash
# Generate bash completions
$ sov-cli completion bash > /etc/bash_completion.d/sov-cli

# Generate zsh completions
$ sov-cli completion zsh > ~/.zsh/completion/_sov-cli
```

**Migration:** No action needed. This is a new command.

### 7. `--output` Flag (json/text)

Control output format for all commands.

**Usage:**
```bash
# JSON output (default)
$ sov-cli search "rust" --output json
{"results": [...]}

# Plain text output
$ sov-cli search "rust" --output plain
1. Result title...
2. Another result...
```

**Migration:** No action needed. Default behavior (JSON) unchanged. Use `--output plain` for human-readable output.

### 8. `--quiet` Flag

Suppress non-essential output.

**Usage:**
```bash
$ sov-cli --quiet compute "2+2"
{"result": 4}
```

**Migration:** No action needed. This is a new flag.

---

## Configuration Changes

### File Location (Unchanged)

Configuration file location remains the same:
- **Linux/macOS:** `~/.config/sov-cli/sovereign.toml`
- **Windows:** `%APPDATA%\sov-cli\sovereign.toml`

### Config File Format (Unchanged)

No changes to `sovereign.toml` format. v2.0.x config files are fully compatible with v2.1.0.

**Example config (works in both v2.0.x and v2.1.0):**
```toml
search_url = "http://localhost:8889"
compute_port = 8083
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8087
request_timeout = 30
```

### New Config Persistence

**Before (v2.0.x):**
- Config was view-only via `sov-cli config`
- Changes required manual editing of `sovereign.toml`

**After (v2.1.0):**
- Config can be modified via CLI: `sov-cli config --key <key> --value <value>`
- Config can be deleted via CLI: `sov-cli config --delete <key>`
- Changes are immediately persisted to disk

**Migration Example:**
```bash
# Old way (still works)
$ nano ~/.config/sov-cli/sovereign.toml

# New way
$ sov-cli config --key compute_port --value 9090
```

---

## CLI Flag Changes

### New Global Flags

| Flag | Short | Description | Added |
|------|-------|-------------|-------|
| `--output FORMAT` | - | Output format: json (default) or plain | v2.1.0 |
| `--quiet` | `-q` | Suppress non-essential output | v2.1.0 |

### Unchanged Flags

All existing v2.0.x flags remain unchanged:
- `--port PORT`: Override model port for compute/vision
- `--timeout SECONDS`: Request timeout (default: 30)
- `--config PATH`: Path to config file
- `--json`: Output as formatted JSON (alias for `--output json`)
- `--verbose`: Verbose debug output

### Renamed Flags

**None.** No flags were renamed in v2.1.0.

### Removed Flags

**None.** All v2.0.x flags remain available in v2.1.0.

---

## API Changes

### For Library Users

If you're using `sov-cli` as a Rust library (`use sov_cli::*;`):

#### Error Type Changes

**Before (v2.0.x):**
```rust
use anyhow::{anyhow, Result};

fn my_function() -> Result<Value> {
    Err(anyhow!("Something went wrong"))
}
```

**After (v2.1.0):**
```rust
use sov_cli::error::SovaError;
use anyhow::Result;

fn my_function() -> Result<Value> {
    Err(SovaError::ToolError {
        tool: "my_tool".to_string(),
        message: "Something went wrong".to_string(),
    }.into())
}
```

#### Module Re-exports

**Before (v2.0.x):**
```rust
// Tool schemas were inconsistent
use sov_cli::tools::compute::schema;
use sov_cli::tools::vision::VISION_MODES;
```

**After (v2.1.0):**
```rust
// All tools export schemas consistently
use sov_cli::tools::{search_schema, compute_schema, vision_schema};
```

#### Runtime Serialization

**Before (v2.0.x):**
```rust
let json = serde_json::to_string_pretty(&value).unwrap();
```

**After (v2.1.0):**
```rust
// Helper function with better error messages
let json = sov_cli::runtime::json_pretty(&value)?;
```

### For CLI Users

**No API changes.** All CLI commands and flags remain backward compatible.

---

## Migration Checklist

Use this checklist to ensure a smooth upgrade from v2.0.x to v2.1.0.

### Pre-Upgrade

- [ ] Backup current configuration: `cp ~/.config/sov-cli/sovereign.toml ~/.config/sov-cli/sovereign.toml.bak`
- [ ] Note current version: `sov-cli --version`
- [ ] Check for any custom scripts using sov-cli (e.g., shell scripts, automation)

### Upgrade Steps

- [ ] Install v2.1.0 (via cargo or download release binary)
- [ ] Verify installation: `sov-cli version` (should show build info)
- [ ] Run health check: `sov-cli doctor --verbose`
- [ ] Validate config: `sov-cli config validate`

### Post-Upgrade Verification

- [ ] Test basic commands:
  ```bash
  sov-cli search "test"
  sov-cli compute "2+2"
  sov-cli version
  sov-cli doctor
  ```
- [ ] Verify config persistence:
  ```bash
  sov-cli config --key compute_port --value 8083
  sov-cli config  # Should show compute_port: 8083
  sov-cli config --delete compute_port
  ```
- [ ] Test new features:
  ```bash
  sov-cli tools list
  sov-cli completion bash
  sov-cli config validate
  sov-cli --quiet search "test"
  ```

### Optional Enhancements

- [ ] Install shell completions:
  ```bash
  sov-cli completion bash > /etc/bash_completion.d/sov-cli
  # or
  sov-cli completion zsh > ~/.zsh/completion/_sov-cli
  ```
- [ ] Try `--output plain` for human-readable output
- [ ] Review new documentation in `docs/` directory

---

## Troubleshooting

### Issue: "Config file not found" after upgrade

**Symptom:** `sov-cli config` reports missing config file

**Cause:** v2.1.0 validates config path more strictly

**Solution:**
```bash
# Create config directory if missing
mkdir -p ~/.config/sov-cli

# Restore backup or create new config
cp ~/.config/sov-cli/sovereign.toml.bak ~/.config/sov-cli/sovereign.toml

# Or start fresh with defaults
sov-cli config validate
```

### Issue: "Unknown config key" when using `--key`/`--value`

**Symptom:** Config set fails with "Unknown config key"

**Cause:** Typo in key name or using unsupported key

**Solution:**
```bash
# Supported keys: search_url, compute_port, vision_see_port, vision_ocr_port, vision_agent_port, request_timeout

# Check current config first
$ sov-cli config

# Use correct key name
$ sov-cli config --key compute_port --value 8083  # Correct
$ sov-cli config --key port --value 8083          # Wrong! Use compute_port
```

### Issue: Port validation error "Must be 1-65535"

**Symptom:** Config set fails for port values

**Cause:** Port outside valid range or non-numeric value

**Solution:**
```bash
# Valid ports: 1-65535
$ sov-cli config --key compute_port --value 8083     # OK
$ sov-cli config --key compute_port --value 0        # Error
$ sov-cli config --key compute_port --value 99999    # Error
$ sov-cli config --key compute_port --value abc      # Error
```

### Issue: URL validation error "Must start with http:// or https://"

**Symptom:** Config set fails for search_url

**Cause:** URL missing required scheme

**Solution:**
```bash
# Valid URLs must include http:// or https://
$ sov-cli config --key search_url --value "http://localhost:8889"   # OK
$ sov-cli config --key search_url --value "localhost:8889"          # Error
$ sov-cli config --key search_url --value "ftp://localhost:8889"    # Error
```

### Issue: Shell completion not working

**Symptom:** Generated completion script doesn't activate

**Cause:** Completion file not sourced by shell

**Solution:**
```bash
# For bash
$ sov-cli completion bash > ~/.local/share/bash-completion/completions/sov-cli
$ source ~/.local/share/bash-completion/completions/sov-cli

# For zsh
$ sov-cli completion zsh > ~/.zsh/completion/_sov-cli
# Add to ~/.zshrc: fpath=(~/.zsh/completion $fpath)
$ compinit

# Verify
$ sov-cli <TAB>  # Should show completions
```

### Issue: Tests failing after upgrade

**Symptom:** Integration tests fail with new v2.1.0

**Cause:** Test expectations may need updating for new error types

**Solution:**
```rust
// Old test code (v2.0.x)
assert!(err.to_string().contains("error message"));

// New test code (v2.1.0)
use sov_cli::error::SovaError;
match err.downcast_ref::<SovaError>() {
    Some(SovaError::ToolError { tool, message }) => {
        assert_eq!(tool, "compute");
        assert!(message.contains("error message"));
    }
    _ => panic!("Unexpected error type"),
}
```

### Issue: Build errors when using as library

**Symptom:** `cargo build` fails after updating sov-cli dependency

**Cause:** Error type changes affect library consumers

**Solution:**
```toml
# In Cargo.toml, update dependency
[dependencies]
sov-cli = "2.1.0"

# Update code to use SovaError
use sov_cli::error::SovaError;
```

---

## Getting Help

If you encounter issues not covered in this guide:

1. **Run diagnostics:**
   ```bash
   sov-cli doctor --verbose
   sov-cli config validate
   ```

2. **Check documentation:**
   - `README.md` - Overview and quick start
   - `docs/QUICKSTART.md` - Practical examples
   - `docs/CONFIG_REFERENCE.md` - Complete config documentation
   - `docs/FAQ.md` - Common questions

3. **Report bugs:**
   - GitHub Issues: https://github.com/sov-matrix/sov-cli/issues
   - Include output of `sov-cli version` and `sov-cli doctor --verbose`

4. **Community support:**
   - GitHub Discussions: https://github.com/sov-matrix/sov-cli/discussions
   - Email: support@sov-matrix.dev

---

## Appendix: Command Comparison

### v2.0.x → v2.1.0 Command Reference

| Command | v2.0.x | v2.1.0 | Notes |
|---------|--------|--------|-------|
| Version info | `--version` | `version`, `--version` | New subcommand with detailed info |
| Health check | `doctor` | `doctor`, `doctor --verbose` | New verbose flag |
| Config view | `config` | `config` | Unchanged |
| Config edit | Manual file edit | `config --key/--value/--delete` | New CLI persistence |
| Config validate | - | `config validate` | New subcommand |
| Tools list | - | `tools list` | New subcommand |
| Completions | - | `completion <shell>` | New subcommand |
| Output format | JSON only | `--output json/plain` | New flag |
| Quiet mode | - | `--quiet` / `-q` | New flag |

---

**Last Updated:** 2026-04-23
**For Version:** 2.1.0
**Previous Version:** 2.0.x
