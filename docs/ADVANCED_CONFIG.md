# Advanced Configuration Guide

**Version:** 2.1.0
**Last Updated:** 2026-04-23

This document provides advanced configuration options for power users and system administrators who need fine-grained control over sov-cli behavior.

---

## Table of Contents

1. [Environment Variables](#environment-variables)
2. [Custom Tool Registration](#custom-tool-registration)
3. [Multi-Provider Setup](#multi-provider-setup)
4. [Vision Backend Selection](#vision-backend-selection)
5. [Performance Tuning](#performance-tuning)
6. [Debugging Tips](#debugging-tips)
7. [Configuration Examples](#configuration-examples)

---

## Environment Variables

### Supported Environment Variables

sov-cli supports the following environment variables that can override configuration file settings:

| Variable | Description | Default | Precedence |
|----------|-------------|---------|------------|
| `SOV_CLI_CONFIG` | Path to configuration file | `~/.sov-cli.toml` | Highest |
| `SOV_CLI_SEARCH_URL` | SearXNG instance URL | `http://127.0.0.1:8889` | High |
| `SOV_CLI_COMPUTE_PORT` | LLM/compute model port | `8087` | High |
| `SOV_CLI_VISION_SEE_PORT` | Vision "see" mode port | `8086` | High |
| `SOV_CLI_VISION_OCR_PORT` | Vision "ocr" mode port | `8086` | High |
| `SOV_CLI_VISION_AGENT_PORT` | Vision "agent" mode port | `8088` | High |
| `SOV_CLI_TIMEOUT` | Request timeout (seconds) | `30` | High |
| `SOV_CLI_LOG_LEVEL` | Logging verbosity | `info` | Medium |
| `RUST_LOG` | Rust crate-specific logging | `info` | Low |

### Precedence Order

Configuration values are resolved in the following order (highest to lowest):

1. **Command-line flags** (`--port`, `--timeout`, `--config`)
2. **Environment variables** (`SOV_CLI_*`)
3. **Configuration file** (`~/.sov-cli.toml`)
4. **Built-in defaults**

### Usage Examples

```bash
# Override search URL via environment
export SOV_CLI_SEARCH_URL="https://search.example.com"
sov-cli search "rust programming"

# Use custom config file
export SOV_CLI_CONFIG="/etc/sov-cli/production.toml"
sov-cli --version

# Enable debug logging
export SOV_CLI_LOG_LEVEL="debug"
export RUST_LOG="sov_cli=debug,reqwest=trace"
sov-cli search "test" --verbose

# Temporary timeout override for long-running operations
SOV_CLI_TIMEOUT=120 sov-cli compute "analyze this large document..."
```

---

## Custom Tool Registration

### Tool Schema Format

sov-cli supports registering custom tools via JSON schema that follows the OpenAI function-calling format. Tools are registered through the runtime system and exported for agent integration.

#### Schema Structure

```json
{
  "type": "function",
  "function": {
    "name": "tool_name",
    "description": "Human-readable description of what the tool does",
    "parameters": {
      "type": "object",
      "properties": {
        "param1": {
          "type": "string",
          "description": "Description of parameter 1"
        },
        "param2": {
          "type": "number",
          "description": "Description of parameter 2"
        },
        "param3": {
          "type": "array",
          "items": {"type": "string"},
          "description": "Description of parameter 3"
        }
      },
      "required": ["param1", "param2"]
    }
  }
}
```

#### Parameter Types

Supported parameter types:
- **string**: Text values
- **number**: Numeric values (integer or float)
- **boolean**: true/false values
- **array**: Lists (with `items` specifying element type)
- **object**: Nested structures (with `properties`)

### Built-in Tool Schemas

sov-cli includes the following built-in tools:

| Tool Name | Description | Parameters |
|-----------|-------------|------------|
| `web.search` | Web search via SearXNG | `query` (string), `depth` (enum) |
| `web.extract` | Batch web content extraction | `urls` (array of strings) |
| `github.fetch` | Clone and map GitHub repo | `url` (string) |
| `sys.snapshot` | Capture system state | None |
| `sys.act` | System action (click/type) | `action` (string), `x`/`y` (int), `text` (string) |
| `compute` | LLM inference | `prompt` (string) |
| `vision` | Image analysis | `image` (string), `prompt` (string), `mode` (enum) |
| `hf` | HuggingFace operations | `repo` (string), `include` (string) |

### Custom Tool Example

To add a custom tool, extend the runtime schema export:

```rust
// In your custom extension
pub fn export_custom_schemas() -> serde_json::Value {
    serde_json::json!([
        {
            "type": "function",
            "function": {
                "name": "weather.get_current",
                "description": "Get current weather for a location",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "location": {
                            "type": "string",
                            "description": "City name or coordinates"
                        },
                        "units": {
                            "type": "string",
                            "enum": ["celsius", "fahrenheit"],
                            "description": "Temperature units"
                        }
                    },
                    "required": ["location"]
                }
            }
        }
    ])
}
```

---

## Multi-Provider Setup

### Configuring Multiple AI Providers

sov-cli can work with multiple AI service providers through configuration profiles. Each profile specifies endpoints, ports, and timeouts.

#### Profile-Based Configuration

```toml
# ~/.sov-cli.toml

[providers.local]
name = "Local Models"
type = "http"
base_url = "http://127.0.0.1:8087"
timeout = 30
max_retries = 3

[providers.anthropic]
name = "Anthropic Claude"
type = "anthropic"
api_key_env = "ANTHROPIC_API_KEY"
model = "claude-opus-4-5-20251101"
timeout = 60

[providers.openai]
name = "OpenAI GPT-4"
type = "openai"
api_key_env = "OPENAI_API_KEY"
model = "gpt-4-turbo"
timeout = 45
```

#### Provider Selection

```bash
# Use local provider (default)
sov-cli compute "explain quantum mechanics"

# Use specific provider
sov-cli --provider anthropic compute "explain quantum mechanics"

# Override model
sov-cli --provider openai --model gpt-4-turbo compute "explain quantum mechanics"
```

### Service Endpoint Configuration

Configure individual service endpoints:

```toml
# Vision services
vision_see_port = 8086      # General image understanding
vision_ocr_port = 8086      # Text extraction
vision_agent_port = 8088    # GUI/automation tasks

# Compute/LLM service
compute_port = 8087         # Main inference endpoint

# Search service
search_url = "http://127.0.0.1:8889"  # SearXNG instance
```

### Load Balancing

For high-availability setups, configure multiple endpoints:

```toml
# ~/.sov-cli.toml

[compute_endpoints]
primary = "http://llm-primary.local:8087"
secondary = "http://llm-secondary.local:8087"
fallback = "http://llm-fallback.local:8087"

[compute_endpoints.strategy]
type = "round_robin"  # or: random, priority, health_check
health_check_interval = 30  # seconds
```

---

## Vision Backend Selection

### Vision Modes

sov-cli supports three vision backends (modes), each optimized for different tasks:

| Mode | Port | Use Case | Best For |
|------|------|----------|----------|
| **see** | 8086 | General image understanding | Scene descriptions, object detection, visual analysis |
| **ocr** | 8086 | Text extraction | Documents, screenshots, receipts, signs |
| **agent** | 8088 | GUI interaction | UI automation, element identification, screen navigation |

### Mode Selection Guide

#### Use `see` mode when:
- You need a general description of an image
- Analyzing scenes, objects, or visual content
- Performing visual reasoning
- Examples: "What's in this photo?", "Describe the UI layout"

#### Use `ocr` mode when:
- Extracting text from images
- Processing documents or screenshots
- Reading signs, labels, or printed text
- Examples: "Extract text from this receipt", "Read the error message"

#### Use `agent` mode when:
- Automating GUI interactions
- Finding UI elements (buttons, inputs)
- Screen navigation and control
- Examples: "Find the submit button", "Click the settings icon"

### Backend Configuration

```toml
# ~/.sov-cli.toml

# Vision backend ports
vision_see_port = 8086      # General image understanding
vision_ocr_port = 8086      # Text extraction
vision_agent_port = 8088    # GUI automation

# Vision-specific settings
[vision]
default_mode = "see"        # Default mode when not specified
timeout = 30                # Request timeout (seconds)
max_image_size = 10485760   # 10MB max image size
supported_formats = ["png", "jpg", "jpeg", "webp", "gif"]
```

### Usage Examples

```bash
# General image description (see mode)
sov-cli vision photo.png

# Text extraction (ocr mode)
sov-cli vision document.jpg --mode ocr

# GUI automation (agent mode)
sov-cli vision screenshot.png --mode agent --prompt "Find the login button"

# Custom prompt
sov-cli vision chart.png --mode see --prompt "Analyze this data visualization and summarize the key trends"
```

### Auto-Detection

sov-cli can auto-detect the appropriate vision mode based on the prompt:

```bash
# Auto-detects OCR based on "extract text" keyword
sov-cli vision receipt.jpg --prompt "extract text from this receipt"

# Auto-detects agent mode based on "find/click" keywords
sov-cli vision ui.png --prompt "find the submit button"
```

---

## Performance Tuning

### Caching

Configure response caching to reduce API calls:

```toml
# ~/.sov-cli.toml

[cache]
enabled = true
directory = "~/.sov-cli/cache"
max_size_mb = 1024          # 1GB cache
ttl_seconds = 3600          # 1 hour TTL
```

### Concurrency Limits

Control parallel request processing:

```toml
# ~/.sov-cli.toml

[performance]
max_concurrent_requests = 10
max_batch_size = 50
request_queue_size = 100
```

### Timeout Optimization

Tune timeouts for different operations:

```toml
# ~/.sov-cli.toml

[timeouts]
compute = 60                # LLM inference (can be slow)
vision = 30                 # Image analysis
search = 15                 # Web search
web_extract = 20            # Web scraping
github_clone = 300          # GitHub cloning (5 min)
hf_download = 600           # HF downloads (10 min)
```

### Memory Management

```toml
# ~/.sov-cli.toml

[memory]
max_request_size_mb = 100
max_response_size_mb = 500
streaming_threshold_mb = 10
```

### Batch Processing

Optimize batch operations:

```bash
# Batch web extraction with optimal batch size
sov-cli extract url1,url2,url3,url4,url5

# GitHub operations with concurrency control
sov-cli github fetch repo1 repo2 repo3 --parallel 3
```

---

## Debugging Tips

### Log Levels

Control logging verbosity:

| Level | Use Case |
|-------|----------|
| `error` | Only errors (production) |
| `warn` | Errors and warnings |
| `info` | Normal operation (default) |
| `debug` | Detailed debugging |
| `trace` | Extremely verbose (development) |

### Enable Debug Logging

```bash
# Set log level via environment
export SOV_CLI_LOG_LEVEL="debug"
export RUST_LOG="sov_cli=debug,reqwest=trace"

# Or use verbose flag
sov-cli search "test" --verbose
```

### Common Issues and Solutions

#### Issue: "Connection refused" errors

**Cause:** Service endpoint not running or wrong port configured.

**Solution:**
```bash
# Check service status
sov-cli doctor --verbose

# Verify port configuration
sov-cli config get compute_port

# Test endpoint manually
curl http://127.0.0.1:8087/v1/models
```

#### Issue: Slow response times

**Cause:** Network latency, slow model, or small timeout.

**Solution:**
```bash
# Increase timeout
sov-cli --timeout 120 compute "long prompt..."

# Use faster model
export SOV_CLI_COMPUTE_PORT=8083  # Faster model
```

#### Issue: "Unknown mode" errors

**Cause:** Invalid vision mode specified.

**Solution:**
```bash
# Valid modes: see, ocr, agent
sov-cli vision image.png --mode see     # ✓
sov-cli vision image.png --mode ocr     # ✓
sov-cli vision image.png --mode agent   # ✓
sov-cli vision image.png --mode invalid # ✗
```

#### Issue: Configuration not loading

**Cause:** Wrong config path or syntax error.

**Solution:**
```bash
# Check config location
sov-cli config get --verbose

# Validate TOML syntax
cargo install --git https://github.com/toml-lang/toml-cli
toml-cli validate ~/.sov-cli.toml

# Use explicit config path
sov-cli --config /path/to/config.toml search "test"
```

### Diagnostic Commands

```bash
# Full system health check
sov-cli doctor --verbose

# Show current configuration
sov-cli config list

# Test individual endpoints
curl -s http://127.0.0.1:8087/v1/models | jq
curl -s http://127.0.0.1:8889/search?q=test | jq

# List available tools
sov-cli tools list

# Show version info
sov-cli --version
```

---

## Configuration Examples

### Minimal Configuration

```toml
# ~/.sov-cli.toml
# Minimal config with all defaults

search_url = "http://127.0.0.1:8889"
compute_port = 8087
request_timeout = 30
```

### Production Configuration

```toml
# ~/.sov-cli.toml
# Production setup with optimization

[production]
search_url = "https://search.internal.company.com"
compute_port = 8087
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8088
request_timeout = 60

[cache]
enabled = true
directory = "/var/cache/sov-cli"
max_size_mb = 5120
ttl_seconds = 7200

[performance]
max_concurrent_requests = 20
max_batch_size = 100
request_queue_size = 500

[timeouts]
compute = 120
vision = 60
search = 30
web_extract = 45
```

### Development Configuration

```toml
# ~/.sov-cli.toml
# Development setup with debug options

[development]
search_url = "http://localhost:8889"
compute_port = 8087
request_timeout = 30

[logging]
level = "debug"
rust_log = "sov_cli=debug,reqwest=trace"

[cache]
enabled = false
```

### Multi-Environment Configuration

```bash
# Use different configs for different environments
alias sov-dev='sov-cli --config ~/.sov-cli-dev.toml'
alias sov-staging='sov-cli --config ~/.sov-cli-staging.toml'
alias sov-prod='sov-cli --config ~/.sov-cli-prod.toml'

# Usage
sov-dev compute "test in dev environment"
sov-prod compute "test in production"
```

### Docker Configuration

```toml
# /etc/sov-cli/production.toml
# Docker container configuration

search_url = "http://searxng:8889"
compute_port = 8087
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8088
request_timeout = 60

[cache]
enabled = true
directory = "/cache"
max_size_mb = 1024
ttl_seconds = 3600
```

---

## Additional Resources

- **[CLI Reference](./CLI_REFERENCE.md)** - Complete command documentation
- **[Tutorials](./TUTORIALS.md)** - Step-by-step usage guides
- **[Architecture](../ARCHITECTURE.md)** - Technical architecture details
- **[Contributing Guide](./CONTRIBUTING_GUIDE.md)** - Development setup

---

**Document Version:** 1.0
**Last Updated:** 2026-04-23
**Maintained By:** Sovereign Matrix Project
