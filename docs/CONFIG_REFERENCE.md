# Configuration Reference

Complete reference for all `sov-cli` configuration options in `sovereign.toml` (default: `~/.sov-cli.toml`).

## Table of Contents

- [Overview](#overview)
- [Configuration File Location](#configuration-file-location)
- [Configuration Precedence](#configuration-precedence)
- [Top-Level Options](#top-level-options)
- [Targets Configuration](#targets-configuration)
- [Example Configurations](#example-configurations)
- [Environment Variables](#environment-variables)
- [CLI Flag Overrides](#cli-flag-overrides)
- [Validation Rules](#validation-rules)

## Overview

`sov-cli` uses a TOML-based configuration file called `sovereign.toml` to store settings for service endpoints, timeouts, and named targets. The configuration system supports:

- **Service endpoints**: URLs and ports for SearXNG, compute, and vision services
- **Request timeouts**: Configurable timeout for HTTP requests
- **Named targets**: Alias system for frequently-used hosts
- **Runtime overrides**: CLI flags can override config file settings
- **Validation**: Built-in validation for ports, URLs, and timeouts

## Configuration File Location

By default, `sov-cli` looks for configuration at:

| Platform | Default Path |
|----------|-------------|
| Linux/macOS/WSL | `~/.sov-cli.toml` |
| Windows | `%USERPROFILE%\.sov-cli.toml` |

You can specify a custom config file location using the `--config` flag:

```bash
sov-cli --config /path/to/custom.toml search "query"
```

## Configuration Precedence

When multiple configuration sources are available, `sov-cli` applies them in the following order (highest to lowest priority):

1. **CLI flags** (e.g., `--port 8083`, `--timeout 60`)
2. **Environment variables** (if set)
3. **Config file** (`~/.sov-cli.toml` or custom path via `--config`)
4. **Default values** (hardcoded in the application)

Example: If you set `compute_port = 8087` in your config file but run `sov-cli --port 8090 compute "prompt"`, the CLI flag (`8090`) takes precedence.

## Top-Level Options

All top-level configuration keys are optional. If omitted, default values are used.

### Service Endpoint Options

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `search_url` | `string` (URL) | `"http://127.0.0.1:8889"` | URL of the SearXNG search instance for web search functionality |
| `compute_port` | `integer` (1-65535) | `8087` | Port number for the compute/LLM service |
| `vision_see_port` | `integer` (1-65535) | `8086` | Port for the vision-see service (general image analysis) |
| `vision_ocr_port` | `integer` (1-65535) | `8086` | Port for the vision-ocr service (text extraction from images) |
| `vision_agent_port` | `integer` (1-65535) | `8088` | Port for the vision-agent service (GUI automation) |
| `request_timeout` | `integer` (seconds) | `30` | Timeout for HTTP requests to service endpoints |

#### Notes

- All port values must be in the range `1-65535` and cannot be `0`
- `search_url` must start with `http://` or `https://`
- `request_timeout` is in seconds and must be `> 0` (recommended: `1-3600`)
- Vision services (`see`, `ocr`, `agent`) can share the same port or use different ports

### Target Resolution Options

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `targets` | `table` | `{ "local" = "127.0.0.1" }` | Named target mappings (hostname aliases) |

The `targets` table maps alias names to host addresses:

```toml
[targets]
local = "127.0.0.1"
prod-server = "127.0.0.1"
gb10 = "10.0.0.50"
```

## Targets Configuration

The `targets` section allows you to define named aliases for host addresses. This is useful when you frequently work with the same servers.

### Example Targets Configuration

```toml
[targets]
# Local development
local = "127.0.0.1"
localhost = "127.0.0.1"

# Production servers
web-server = "127.0.0.1"
db-server = "127.0.0.1"
gpu-node = "10.0.0.100"

# Cloud/remote instances
aws-gpu = "ec2-xx-xx-xx-xx.compute.amazonaws.com"
colab = "172.28.0.12"
```

### Default Targets

By default, `sov-cli` includes one target:

- **`local`**: Maps to `127.0.0.1`

### Accessing Targets

Targets are currently defined in the config structure for future use. The primary use case is for tool operations that need to connect to specific hosts.

## Example Configurations

### Minimal Configuration

For most users, the default configuration works out of the box. You can create an empty config file or omit it entirely:

```toml
# Empty config - all values use defaults
```

Or simply don't create a config file - `sov-cli` will use built-in defaults.

### Development Configuration

For local development with all services running on localhost:

```toml
# Development config - all services on localhost
search_url = "http://127.0.0.1:8889"
compute_port = 8087
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8088
request_timeout = 30

[targets]
local = "127.0.0.1"
dev = "127.0.0.1"
```

### Production Configuration

For production use with remote services:

```toml
# Production config - remote services
search_url = "https://search.example.com"
compute_port = 9000
vision_see_port = 9001
vision_ocr_port = 9002
vision_agent_port = 9003
request_timeout = 60

[targets]
production = "prod-server.example.com"
backup = "backup-server.example.com"
gpu-cluster = "gpu-node-1.internal"
```

### Full Configuration Example

A comprehensive configuration with all options specified:

```toml
# ================================================================
# sov-cli Configuration
# ================================================================

# Service Endpoints
search_url = "http://127.0.0.1:8889"
compute_port = 8087
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8088
request_timeout = 30

# Named Targets (host aliases)
[targets]
# Local/development
local = "127.0.0.1"
localhost = "127.0.0.1"

# Home network
nas = "127.0.0.1"
pi4 = "127.0.0.1"
gb10 = "10.0.0.50"

# Remote/Cloud
aws-gpu = "ec2-11-222-333-44.compute.amazonaws.com"
colab = "172.28.0.12"
```

## Environment Variables

Currently, `sov-cli` does not use environment variables for configuration. All configuration is done through:

1. The `sovereign.toml` config file
2. CLI flags (runtime overrides)

**Note**: Future versions may add environment variable support for API keys and sensitive settings.

## CLI Flag Overrides

CLI flags take precedence over config file settings. This allows you to temporarily override settings without modifying the config file.

### Available CLI Flags

| Flag | Type | Overrides | Example |
|------|------|-----------|---------|
| `--port <PORT>` | `integer` | All service ports (compute/vision) | `sov-cli --port 8090 compute "prompt"` |
| `--timeout <SECONDS>` | `integer` | `request_timeout` | `sov-cli --timeout 60 search "query"` |
| `--config <PATH>` | `string` | Config file path | `sov-cli --config custom.toml search "query"` |
| `--json` | `boolean` | Output format | `sov-cli --json search "query"` |
| `--verbose` | `boolean` | Verbosity level | `sov-cli --verbose doctor` |
| `--quiet`, `-q` | `boolean` | Suppress non-essential output | `sov-cli --quiet search "query"` |
| `--output <FORMAT>` | `string` | Output format (`json`/`plain`) | `sov-cli --output plain search "query"` |

### CLI Override Examples

```bash
# Use a different compute port for one command
sov-cli --port 8090 compute "Explain quantum computing"

# Override timeout for a slow search
sov-cli --timeout 120 search "complex query"

# Use a custom config file
sov-cli --config ~/my-config.toml doctor

# Combine multiple overrides
sov-cli --port 9000 --timeout 60 --verbose compute "test"
```

## Validation Rules

### Port Validation

All port configurations (`compute_port`, `vision_see_port`, `vision_ocr_port`, `vision_agent_port`) are validated:

- **Type**: Must be an integer
- **Range**: `1-65535` (valid TCP/UDP port range)
- **Forbidden**: Port `0` is not allowed

**Example errors**:

```bash
# Invalid port (0)
$ sov-cli config set compute_port 0
Error: Invalid port: 0. Must be 1-65535

# Invalid port (out of range)
$ sov-cli config set compute_port 99999
Error: Invalid port: 99999. Must be 1-65535
```

### URL Validation

The `search_url` must be a valid HTTP/HTTPS URL:

- **Scheme**: Must start with `http://` or `https://`
- **Format**: Standard URL format

**Example errors**:

```bash
# Invalid scheme
$ sov-cli config set search_url "ftp://example.com"
Error: Invalid URL: ftp://example.com. Must start with http:// or https://

# Missing scheme
$ sov-cli config set search_url "example.com"
Error: Invalid URL: example.com. Must start with http:// or https://
```

### Timeout Validation

The `request_timeout` value must be a positive integer:

- **Type**: Must be an integer
- **Range**: `1-3600` seconds (recommended)
- **Forbidden**: `0` is not allowed

**Example errors**:

```bash
# Invalid timeout (0)
$ sov-cli config set request_timeout 0
Error: Invalid request_timeout: 0. Must be 1-3600

# Invalid timeout (non-numeric)
$ sov-cli config set request_timeout "forever"
Error: Invalid request_timeout: forever. Must be a number (1-3600)
```

### Validation Commands

Validate your configuration at any time:

```bash
# Check if config is valid
$ sov-cli config validate
Config is valid ✓

# Validation with errors (example)
$ sov-cli config validate
✗ compute_port cannot be zero
✗ search_url must start with http:// or https://, got: ftp://invalid.com
```

## Configuration Management Commands

### View Configuration

```bash
# View all configuration as JSON
$ sov-cli config
{
  "targets": {
    "local": "127.0.0.1"
  },
  "search_url": "http://127.0.0.1:8889",
  "compute_port": 8087,
  "vision_see_port": 8086,
  "vision_ocr_port": 8086,
  "vision_agent_port": 8088,
  "request_timeout": 30
}
```

### Set Configuration Values

```bash
# Set a configuration value
$ sov-cli config set compute_port 9000
{"status":"config_updated","key":"compute_port","value":"9000"}

# Set search URL
$ sov-cli config set search_url "https://search.example.com"
{"status":"config_updated","key":"search_url","value":"https://search.example.com"}

# Set timeout
$ sov-cli config set request_timeout 60
{"status":"config_updated","key":"request_timeout","value":"60"}
```

### Delete Configuration Values

```bash
# Delete a configuration key (reverts to default)
$ sov-cli config set --delete compute_port
{"deleted":"compute_port"}

# After deletion, the default value (8087) will be used
```

### Supported Configuration Keys

The following keys can be set/ deleted via `sov-cli config`:

- `search_url`
- `compute_port`
- `vision_see_port`
- `vision_ocr_port`
- `vision_agent_port`
- `request_timeout`

**Note**: The `targets` table cannot be modified via CLI commands in the current version. Edit the config file directly to manage targets.

## Troubleshooting

### Config File Not Found

If your config file is not being loaded:

```bash
# Check where sov-cli looks for the config
$ sov-cli --verbose doctor
Config file: /home/user/.sov-cli.toml

# Verify the file exists
$ ls -la ~/.sov-cli.toml

# Use a custom config path
$ sov-cli --config /path/to/config.toml search "query"
```

### Invalid Configuration

If you see validation errors:

```bash
# Validate your config
$ sov-cli config validate

# Check for syntax errors (TOML format)
$ cat ~/.sov-cli.toml

# Reset to defaults by deleting the config
$ rm ~/.sov-cli.toml
```

### Service Connection Issues

If services are not responding:

```bash
# Check service health
$ sov-cli doctor

# Check service status (with verbose output)
$ sov-cli doctor --verbose

# Verify ports are correct
$ sov-cli config
```

### Permissions Issues

If you cannot write to the config file:

```bash
# Check file permissions
$ ls -la ~/.sov-cli.toml

# Fix permissions (Linux/macOS)
$ chmod 644 ~/.sov-cli.toml

# Use a custom config location
$ sov-cli --config ~/my-config.toml config set compute_port 9000
```

## Best Practices

1. **Start with defaults**: Don't create a config file unless you need to customize settings
2. **Use version control**: Keep your config in version control (with sensitive data redacted)
3. **Document custom ports**: If you change ports, document why and what service uses them
4. **Validate after changes**: Run `sov-cli config validate` after modifying the config
5. **Use doctor for debugging**: Run `sov-cli doctor` to check service connectivity
6. **Backup your config**: Keep a backup of your working configuration

## Related Documentation

- [Quick Start Guide](QUICKSTART.md) - Getting started with sov-cli
- [Advanced Configuration](ADVANCED_CONFIG.md) - Advanced config topics
- [CLI Reference](CLI_REFERENCE.md) - Complete CLI command reference
- [Tutorials](TUTORIALS.md) - Step-by-step usage examples

---

**Last Updated**: 2026-04-23
**Version**: 2.1.0
