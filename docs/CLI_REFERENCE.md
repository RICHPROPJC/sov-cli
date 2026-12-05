# sov-cli CLI Reference

**Version:** 2.1.0
**Description:** Sovereign CLI — vision, web, GitHub, HuggingFace

## Global Options

These options can be used with any subcommand:

| Option | Short | Default | Description |
|--------|-------|---------|-------------|
| `--port <PORT>` | - | None | Model port for compute/vision commands |
| `--timeout <SECONDS>` | - | 30 | Request timeout in seconds |
| `--config <PATH>` | - | `~/.sov-cli.toml` | Path to config file |
| `--json` | - | false | Output as formatted JSON |
| `--verbose` | - | false | Verbose debug output |
| `--quiet` | `-q` | false | Suppress non-essential output |
| `--output <FORMAT>` | - | json | Output format: json (default) or plain |

## Subcommands

### search

Search the web via local SearXNG instance.

```bash
sov-cli search <QUERY> [--depth <DEPTH>]
```

**Arguments:**
- `QUERY` - Search query string

**Options:**
- `--depth <DEPTH>` - Search depth: `shallow` (5 results), `balanced` (15 results, default), or `deep` (30 results)

**Examples:**
```bash
# Basic search with balanced depth (15 results)
sov-cli search "rust programming"

# Deep search for comprehensive results
sov-cli search "machine learning tutorials" --depth deep

# Shallow search for quick results
sov-cli search "weather tokyo" --depth shallow
```

---

### read

Read content from a URL or local file (auto-detects based on path).

```bash
sov-cli read <PATH>
```

**Arguments:**
- `PATH` - URL starting with `http://` or `https://`, or local file path

**Examples:**
```bash
# Read from a URL
sov-cli read https://example.com/article

# Read a local file
sov-cli read /home/user/document.txt

# Read a markdown file
sov-cli read ./README.md
```

---

### compute

Run LLM inference using a local model proxy.

```bash
sov-cli compute <PROMPT>
```

**Arguments:**
- `PROMPT` - Prompt text to send to the model

**Global Options:**
- Use `--port <PORT>` to specify the compute/vision model port (overrides config)

**Examples:**
```bash
# Basic compute with default port
sov-cli compute "Explain quantum computing in simple terms"

# Compute with custom port
sov-cli --port 8083 compute "Write a haiku about coding"

# Compute with timeout
sov-cli --timeout 60 compute "Analyze this long text..."
```

---

### vision

Analyze an image with a vision model. Supports different modes for various use cases.

```bash
sov-cli vision <IMAGE> [--prompt <PROMPT>] [--mode <MODE>]
```

**Arguments:**
- `IMAGE` - Image file path or URL (e.g., `./photo.jpg` or `https://example.com/image.png`)

**Options:**
- `--prompt <PROMPT>` - Instruction prompt for the vision model (default: "Describe this image in detail.")
- `--mode <MODE>` - Vision mode:
  - `see` - General image analysis (default)
  - `ocr` - Text extraction from images
  - `agent` - GUI automation operations

**Examples:**
```bash
# General image description
sov-cli vision ./screenshot.png

# Extract text from an image
sov-cli vision ./document.jpg --mode ocr --prompt "Extract all text from this image"

# GUI automation analysis
sov-cli vision ./ui-screenshot.png --mode agent --prompt "Find the submit button coordinates"

# Analyze a remote image
sov-cli vision https://example.com/photo.jpg --prompt "What objects are in this image?"
```

---

### act

Execute a shell command. The command is passed to `sh -c`.

```bash
sov-cli act <COMMAND>
```

**Arguments:**
- `COMMAND` - Shell command to execute

**Global Options:**
- Use `--timeout <SECONDS>` to set command timeout (default: 30)

**Examples:**
```bash
# List files in current directory
sov-cli act "ls -la"

# Run a script
sov-cli act "./build.sh"

# Chain commands
sov-cli act "cd /tmp && ls"

# Custom timeout for long-running commands
sov-cli --timeout 120 act "make build"
```

---

### github

Clone and map a GitHub repository for analysis.

```bash
sov-cli github <REPO>
```

**Arguments:**
- `REPO` - Repository URL or owner/repo format (e.g., `facebook/react` or `https://github.com/facebook/react`)

**Examples:**
```bash
# Clone using owner/repo format
sov-cli github rust-lang/rust

# Clone using full URL
sov-cli github https://github.com/microsoft/vscode

# Clone a specific branch (add .git to URL)
sov-cli github https://github.com/torvalds/linux.git
```

---

### hf

Download or list HuggingFace model/dataset files.

```bash
sov-cli hf <REPO> [--include <PATTERN>]
```

**Arguments:**
- `REPO` - HuggingFace repository in format `owner/name` (e.g., `meta-llama/Llama-3.1-8B`)

**Options:**
- `--include <PATTERN>` - File pattern to include (e.g., `*.safetensors`, `*.json`)

**Examples:**
```bash
# List all files in a model repository
sov-cli hf meta-llama/Llama-3.1-8B

# Download only specific file types
sov-cli hf meta-llama/Llama-3.1-8B --include "*.safetensors"

# Download configuration files
sov-cli hf microsoft/Phi-3 --include "*.json"

# Download dataset files matching pattern
sov-cli hf datasets/common_crawl --include "subset-*"
```

---

### snapshot

Capture a screenshot with optional vision analysis.

```bash
sov-cli snapshot [--vision-mode <MODE>] [--vision-prompt <PROMPT>]
```

**Options:**
- `--vision-mode <MODE>` - Vision mode for analysis: `see` (default), `ocr`, or `agent`
- `--vision-prompt <PROMPT>` - Optional prompt for vision analysis

**Examples:**
```bash
# Capture screenshot without analysis
sov-cli snapshot

# Capture and analyze with vision
sov-cli snapshot --vision-prompt "Describe what's on screen"

# Capture and extract text
sov-cli snapshot --vision-mode ocr --vision-prompt "Extract all visible text"

# Capture for GUI automation
sov-cli snapshot --vision-mode agent --vision-prompt "Find clickable elements"
```

---

### config

View or modify configuration settings.

```bash
sov-cli config [--key <KEY> --value <VALUE>] [--delete <KEY>]
```

**Modes:**

1. **View config** (no arguments):
   ```bash
   sov-cli config
   ```
   Displays current configuration as JSON.

2. **Set a value**:
   ```bash
   sov-cli config --key <KEY> --value <VALUE>
   ```
   Updates a configuration key and saves to disk.

3. **Delete a key**:
   ```bash
   sov-cli config --delete <KEY>
   ```
   Removes a configuration key and saves to disk.

**Supported Keys:**
- `search_url` - SearXNG instance URL (must start with `http://` or `https://`)
- `compute_port` - Port for compute service (1-65535)
- `vision_see_port` - Port for vision see mode (1-65535)
- `vision_ocr_port` - Port for vision OCR mode (1-65535)
- `vision_agent_port` - Port for vision agent mode (1-65535)
- `request_timeout` - Request timeout in seconds (1-3600)

**Examples:**
```bash
# View current configuration
sov-cli config

# Set compute port
sov-cli config --key compute_port --value 8083

# Set search URL
sov-cli config --key search_url --value "https://search.example.com"

# Delete a configuration key
sov-cli config --delete compute_port

# Set request timeout
sov-cli config --key request_timeout --value 60
```

**Validation:**
- Port values must be between 1-65535
- URLs must start with `http://` or `https://`
- Timeout must be between 1-3600 seconds

---

### config-validate

Validate configuration values and report any errors.

```bash
sov-cli config-validate
```

**Output:**
- Prints `Config is valid ✓` if no errors found
- Lists all validation errors with `✗` prefix if issues exist

**Examples:**
```bash
# Validate current configuration
sov-cli config-validate

# Output examples:
# Config is valid ✓
#
# Or with errors:
# ✗ Invalid port: compute_port must be 1-65535
# ✗ Invalid URL: search_url must start with http:// or https://
```

---

### completion

Generate shell completion script for interactive command completion.

```bash
sov-cli completion <SHELL>
```

**Arguments:**
- `SHELL` - Shell type: `bash`, `zsh`, `fish`, `elvish`, or `powershell`

**Installation Examples:**

**Bash:**
```bash
# Generate and load completions for current session
sov-cli completion bash | source

# Install permanently
sov-cli completion bash > ~/.local/share/bash-completion/completions/sov-cli
```

**Zsh:**
```bash
# Generate and load completions for current session
sov-cli completion zsh | source

# Install permanently
sov-cli completion zsh > ~/.zsh/completion/_sov-cli
```

**Fish:**
```bash
# Generate and load completions for current session
sov-cli completion fish | source

# Install permanently
sov-cli completion fish > ~/.config/fish/completions/sov-cli.fish
```

---

### tools

List all available runtime tools with their schemas and capabilities.

```bash
sov-cli tools
```

**Output:**
- JSON array containing all registered tool schemas
- Each tool includes name, description, and parameter schema

**Examples:**
```bash
# List all available tools
sov-cli tools

# Example output:
# {
#   "tools": [
#     {
#       "name": "web_search",
#       "description": "Search the web...",
#       "parameters": {...}
#     },
#     ...
#   ]
# }
```

---

### version

Show version and build information.

```bash
sov-cli version
```

**Output:**
- Version number
- Git describe string
- Build timestamp
- Target triple (platform/architecture)

**Examples:**
```bash
sov-cli version

# Example output:
# sov-cli 2.1.0
# git: 2.1.0-0-g1234567
# built: 2026-04-23T12:34:56Z
# target: x86_64-unknown-linux-gnu
```

---

### doctor

Check health of configured service endpoints.

```bash
sov-cli doctor [--verbose]
```

**Options:**
- `--verbose` - Show detailed diagnostic information

**Services Checked:**
- SearXNG (search_url)
- Compute service (compute_port)
- Vision See service (vision_see_port)
- Vision OCR service (vision_ocr_port)
- Vision Agent service (vision_agent_port)

**Output:**
For each service, reports:
- Status: `UP` or `DOWN`
- URL/endpoint
- Response time in milliseconds
- HTTP status code (if applicable)
- Error message (if service is down)

**Examples:**
```bash
# Basic health check
sov-cli doctor

# Verbose health check with full details
sov-cli doctor --verbose

# Example output:
# {
#   "searxng": {
#     "status": "UP",
#     "url": "http://localhost:8080/search",
#     "response_time_ms": 45,
#     "http_status": 200
#   },
#   "compute": {
#     "status": "DOWN",
#     "url": "http://localhost:8081",
#     "response_time_ms": 5,
#     "error": "Connection refused"
#   },
#   ...
# }
```

---

## Configuration File

The default configuration file is located at `~/.sov-cli.toml`. You can override this with the `--config` global option.

**Example Configuration:**
```toml
# SearXNG search instance URL
search_url = "http://localhost:8080/search"

# Compute service port
compute_port = 8081

# Vision service ports
vision_see_port = 8082
vision_ocr_port = 8083
vision_agent_port = 8084

# Request timeout in seconds
request_timeout = 30
```

## Exit Codes

- `0` - Success
- `1` - Generic error
- `2` - Validation error (invalid arguments, configuration, etc.)

## See Also

- [README.md](../README.md) - Project overview and getting started
- [CHANGELOG.md](../CHANGELOG.md) - Version history and changes
