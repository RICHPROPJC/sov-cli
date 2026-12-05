# sov-cli Tutorials

**Version:** 2.1.0
**Last Updated:** 2026-04-23

This document provides detailed, step-by-step tutorials for real-world usage scenarios with sov-cli. Each tutorial includes example commands, expected outputs, and troubleshooting tips.

---

## Table of Contents

1. [Setting up sov-cli for the First Time](#tutorial-1-first-time-setup)
2. [Web Search and Research Workflow](#tutorial-2-web-search-research)
3. [GitHub Repository Analysis Workflow](#tutorial-3-github-analysis)
4. [Hugging Face Model Discovery and Download](#tutorial-4-huggingface-models)
5. [Vision Analysis Workflow](#tutorial-5-vision-analysis)
6. [Building Custom Tools](#tutorial-6-custom-tools)
7. [Integrating with External Services](#tutorial-7-external-integration)

---

## Tutorial 1: Setting up sov-cli for the First Time

### Overview

This tutorial guides you through the initial setup and configuration of sov-cli, including installation verification, configuration file creation, and health checks.

### Prerequisites

- **Rust toolchain** (1.70 or later)
- **Git** (for GitHub operations)
- **Curl** (for web scraping and API calls)

### Step 1: Installation

Install sov-cli from source:

```bash
# Navigate to the source directory
cd /path/to/sov-cli

# Install via cargo
cargo install --path .

# Verify installation
sov-cli --version
```

**Expected Output:**
```
sov-cli 2.1.0
git: 2.1.0-0-g1234567
built: 2026-04-23T12:34:56.789Z
target: x86_64-unknown-linux-gnu
```

**Troubleshooting:**
- If `sov-cli: command not found`, add `~/.cargo/bin` to your PATH:
  ```bash
  export PATH="$HOME/.cargo/bin:$PATH"
  ```
- If Rust is not installed, install it via rustup:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

### Step 2: Configuration File Creation

Create a default configuration file:

```bash
# Generate default config
cat > ~/.sov-cli.toml << 'EOF'
# sov-cli configuration file
# Location: ~/.sov-cli.toml

# SearXNG search endpoint
search_url = "http://127.0.0.1:8889"

# Vision model ports
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8088

# Compute/LLM model port
compute_port = 8083

# Default request timeout (seconds)
request_timeout = 30
EOF
```

**Configuration Options Explained:**

| Option | Description | Default |
|--------|-------------|---------|
| `search_url` | SearXNG instance URL for web search | `http://127.0.0.1:8889` |
| `vision_see_port` | Port for general image understanding | `8086` |
| `vision_ocr_port` | Port for text extraction | `8086` |
| `vision_agent_port` | Port for GUI/automation tasks | `8088` |
| `compute_port` | Port for LLM inference | `8083` |
| `request_timeout` | Network request timeout in seconds | `30` |

### Step 3: Health Check

Run the built-in doctor command to verify your setup:

```bash
sov-cli doctor
```

**Expected Output (Success):**
```
=== sov-cli Doctor ===
✓ Config file: OK (~/.sov-cli.toml)
✓ Search endpoint: OK (http://127.0.0.1:8889)
✓ Compute port: OK (8083)
✓ Vision ports: OK (see: 8086, ocr: 8086, agent: 8088)
✓ Request timeout: OK (30s)
✓ TOML parsing: Valid

System: x86_64-unknown-linux-gnu
Version: 2.1.0
Build: 2026-04-23T12:34:56.789Z
```

**Expected Output (Configuration Issues):**
```
=== sov-cli Doctor ===
✗ Config file: MISSING
  Create ~/.sov-cli.toml with default settings

✗ Search endpoint: INVALID
  Current: http://localhost:9999
  Expected: http://127.0.0.1:8889
  Fix: sov-cli config --key search_url --value http://127.0.0.1:8889

✓ Compute port: OK (8083)
```

### Step 4: List Available Tools

Verify all tools are registered and available:

```bash
sov-cli tools
```

**Expected Output:**
```json
{
  "status": "success",
  "data": {
    "tools": [
      {
        "name": "web_search_searxng",
        "description": "Search the web via SearXNG"
      },
      {
        "name": "llm_inference",
        "description": "LLM inference"
      },
      {
        "name": "vision_analysis",
        "description": "Image analysis (see/ocr/agent)"
      },
      {
        "name": "github_clone_map",
        "description": "Clone and map GitHub repositories"
      },
      {
        "name": "huggingface_list",
        "description": "List HuggingFace model files"
      }
    ]
  }
}
```

---

## Tutorial 2: Web Search and Research Workflow

### Overview

Learn how to use sov-cli for comprehensive web research, from basic queries to deep searches with result filtering.

### Basic Search

Perform a simple web search:

```bash
sov-cli search "rust async programming"
```

**Expected Output:**
```json
{
  "status": "success",
  "data": {
    "query": "rust async programming",
    "depth": "balanced",
    "results": [
      {
        "title": "Asynchronous Programming in Rust",
        "url": "https://rust-lang.github.io/async-book/",
        "snippet": "Comprehensive guide to async/await in Rust..."
      },
      {
        "title": "Tokio - Async Runtime for Rust",
        "url": "https://tokio.rs/",
        "snippet": "A platform for writing asynchronous I/O applications..."
      }
    ]
  }
}
```

### Depth-Controlled Search

Control the number of results with depth levels:

```bash
# Shallow search (5 results) - quick overview
sov-cli search "machine learning basics" --depth shallow

# Balanced search (15 results) - default
sov-cli search "machine learning basics" --depth balanced

# Deep search (30 results) - comprehensive research
sov-cli search "machine learning basics" --depth deep
```

**Depth Comparison:**

| Depth | Results | Use Case |
|-------|---------|----------|
| `shallow` | 5 | Quick fact-checking |
| `balanced` | 15 | General research (default) |
| `deep` | 30 | Comprehensive analysis |

### Research Workflow Example

Combine search with read for deeper analysis:

```bash
# 1. Search for a topic
sov-cli search "climate change solutions" --depth deep > search_results.json

# 2. Extract URLs from results
jq '.data.results[].url' search_results.json > urls.txt

# 3. Read and analyze specific articles
sov-cli read https://example.com/article1
sov-cli read https://example.com/article2
```

### Troubleshooting

**Issue:** "Search endpoint unavailable"
**Solution:** Verify SearXNG is running on port 8889:
```bash
curl http://127.0.0.1:8889
```

**Issue:** "No results found"
**Solution:** Try a broader query or increase depth:
```bash
sov-cli search "broader topic" --depth deep
```

---

## Tutorial 3: GitHub Repository Analysis Workflow

### Overview

Learn how to clone, map, and analyze GitHub repositories using sov-cli's github command.

### Basic Repository Cloning

Clone a repository by owner/name format:

```bash
sov-cli github rust-lang/rust
```

**Expected Output:**
```
Repository Map for rust-lang/rust:
- Cargo.toml
- README.md
- src/
  - main.rs
  - lib.rs
  - tools.rs
- tests/
  - integration_test.rs
- .github/
  - workflows/
    - ci.yml
```

### Clone by Full URL

Clone using a complete GitHub URL:

```bash
sov-cli github https://github.com/torvalds/linux
```

**Expected Output:**
```
Repository Map for https://github.com/torvalds/linux:
- COPYING
- CREDITS
- README
- Makefile
- kernel/
  - sched/
    - core.c
  - mm/
    - page_alloc.c
- drivers/
  - net/
    - ethernet/
```

### Workflow Example: Analyze a Repository

```bash
# 1. Clone and map the repository
sov-cli github facebook/react > react_tree.txt

# 2. Count file types
grep -E '\.(js|ts|jsx|tsx)$' react_tree.txt | wc -l

# 3. Find configuration files
grep -E '(package\.json|tsconfig\.json|webpack\.config\.js)' react_tree.txt

# 4. Identify test files
grep -i test react_tree.txt
```

### Troubleshooting

**Issue:** "Failed to clone repository"
**Possible Causes:**
1. Invalid repository URL or owner/name
2. Network connectivity issues
3. Private repository (requires authentication)

**Solutions:**
```bash
# Verify repository exists
curl -I https://github.com/owner/repo

# Check git is installed
git --version

# Test with a known public repo
sov-cli github rust-lang/rust
```

**Issue:** "Permission denied"
**Solution:** Ensure you have access to private repositories and git is configured:
```bash
git config --global user.name "Your Name"
git config --global user.email "you@example.com"
```

---

## Tutorial 4: Hugging Face Model Discovery and Download

### Overview

Explore and download models from HuggingFace using sov-cli's hf command.

### List All Model Files

List all files in a HuggingFace repository:

```bash
sov-cli hf meta-llama/Llama-3.1-8B
```

**Expected Output:**
```json
{
  "status": "success",
  "repo": "meta-llama/Llama-3.1-8B",
  "files": [
    {
      "path": "config.json",
      "size": 1024,
      "type": "file",
      "download_url": "https://huggingface.co/meta-llama/Llama-3.1-8B/resolve/main/config.json"
    },
    {
      "path": "model.safetensors",
      "size": 15000000000,
      "type": "file",
      "download_url": "https://huggingface.co/meta-llama/Llama-3.1-8B/resolve/main/model.safetensors"
    }
  ],
  "count": 2
}
```

### Filter by File Pattern

Download specific file types using pattern matching:

```bash
# Download only configuration files
sov-cli hf microsoft/DialoGPT-medium --include ".json"

# Download only model weights
sov-cli hf meta-llama/Llama-3.1-8B --include ".safetensors"

# Download tokenizer files
sov-cli hf gpt2 --include "tokenizer"
```

**Pattern Filtering Examples:**

| Pattern | Matches | Use Case |
|---------|---------|----------|
| `.json` | `config.json`, `tokenizer.json` | Configuration files |
| `.safetensors` | `model.safetensors` | Model weights |
| `tokenizer` | `tokenizer.json`, `tokenizer_config.json` | Tokenizer data |

### Workflow Example: Download a Model

```bash
# 1. List model files
sov-cli hf meta-llama/Llama-3.1-8B > model_files.json

# 2. Extract download URLs
jq '.data.files[].download_url' model_files.json > download_urls.txt

# 3. Download specific files
while read url; do
  wget "$url"
done < download_urls.txt
```

### Troubleshooting

**Issue:** "Repository not found"
**Solution:** Verify the model ID is correct:
```bash
# Valid format: owner/model-name
sov-cli hf meta-llama/Llama-3.1-8B  # Correct
sov-cli hf Llama-3.1-8B  # Incorrect - missing owner
```

**Issue:** "No matching files"
**Solution:** Broaden your pattern or list all files:
```bash
# List all files first
sov-cli hf repo/model --include ""
```

---

## Tutorial 5: Vision Analysis Workflow

### Overview

Use sov-cli's vision capabilities for image analysis, OCR, and agent-based reasoning.

### General Image Analysis (see mode)

Analyze an image for general content:

```bash
sov-cli vision see /path/to/image.jpg --prompt "Describe this image in detail"
```

**Expected Output:**
```
Analysis: The image shows a sunset over a mountain range with orange and purple hues.
A lake reflects the colors in the foreground. Trees silhouette against the sky.
Confidence: 0.94
```

### OCR Text Extraction

Extract text from images using OCR mode:

```bash
sov-cli vision ocr document.jpg --output json
```

**Expected Output:**
```json
{
  "status": "success",
  "mode": "ocr",
  "text": "INVOICE #12345\nDate: 2026-04-23\nAmount: $1,500.00",
  "confidence": 0.89
}
```

### Agent Mode for GUI Tasks

Use agent mode for interactive GUI analysis:

```bash
sov-cli vision agent screenshot.png --prompt "Find the submit button and describe its location"
```

**Expected Output:**
```
Agent Analysis: Located a blue submit button in the bottom-right corner of the form.
Position: x=850, y=600
Confidence: 0.92
Recommended Action: Click at coordinates (850, 600)
```

### Workflow Example: Batch Process Images

```bash
# Process multiple images with OCR
for img in *.jpg; do
  echo "Processing $img..."
  sov-cli vision ocr "$img" --output json >> ocr_results.json
done

# Analyze results
jq '.text' ocr_results.json
```

### Troubleshooting

**Issue:** "Vision model unavailable"
**Solution:** Verify vision models are running on correct ports:
```bash
# Check see mode (port 8086)
curl http://127.0.0.1:8086/health

# Check agent mode (port 8088)
curl http://127.0.0.1:8088/health
```

**Issue:** "Low OCR accuracy"
**Solution:** Ensure image quality is sufficient:
- Use high-resolution images (300 DPI or higher)
- Ensure good lighting and contrast
- Pre-process images to enhance text contrast

---

## Tutorial 6: Building Custom Tools

### Overview

Extend sov-cli by creating custom tools that integrate with the runtime system.

### Tool Registration

Tools are registered in the runtime system via the `tools/mod.rs` registry:

```rust
// Example: Register a custom tool
pub struct CustomTool;

impl Tool for CustomTool {
    fn name(&self) -> &str {
        "custom_tool"
    }

    fn description(&self) -> &str {
        "A custom tool demonstration"
    }

    fn execute(&self, input: Value) -> Result<Value> {
        Ok(json!({
            "status": "success",
            "result": "Custom execution complete"
        }))
    }
}
```

### Adding a New Command

1. **Define the command in `src/cmd/mod.rs`:**

```rust
pub enum Commands {
    // ... existing commands
    Custom {
        #[arg(short, long)]
        option: String,
    },
}
```

2. **Add dispatch logic:**

```rust
Commands::Custom { option } => {
    tools::custom::execute(option).await?;
}
```

3. **Implement the tool in `src/tools/custom.rs`:**

```rust
pub async fn execute(option: String) -> Result<Value> {
    Ok(json!({
        "status": "success",
        "option": option
    }))
}
```

### Testing Custom Tools

Add unit tests in the same file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_custom_tool() {
        let result = execute("test".to_string()).await.unwrap();
        assert_eq!(result["status"], "success");
    }
}
```

### Troubleshooting

**Issue:** "Tool not registered"
**Solution:** Ensure tool is added to the registry in `tools/mod.rs`

**Issue:** "Command not recognized"
**Solution:** Verify command enum variant and dispatch logic are properly connected

---

## Tutorial 7: Integrating with External Services

### Overview

Integrate sov-cli with external APIs and services for extended functionality.

### REST API Integration

Use the `web` tool to fetch data from REST APIs:

```bash
# Fetch JSON data from an API
sov-cli read https://api.example.com/data
```

### Shell Integration

Execute shell commands and capture output:

```bash
# Run a command with timeout
sov-cli act "make build" --timeout 120
```

### Configuration Management

Manage multiple service configurations:

```bash
# Set API endpoint
sov-cli config --key search_url --value https://api.example.com

# Set custom port
sov-cli config --key compute_port --value 9000

# Validate configuration
sov-cli config-validate
```

### Workflow Example: CI/CD Integration

```bash
#!/bin/bash
# ci_pipeline.sh

# 1. Health check
sov-cli doctor || exit 1

# 2. Run tests
sov-cli act "cargo test" --timeout 300

# 3. Build
sov-cli act "cargo build --release" --timeout 600

# 4. Verify binary
./target/release/sov-cli version
```

### Troubleshooting

**Issue:** "Configuration validation failed"
**Solution:** Check configuration file syntax:
```bash
# Validate TOML syntax
cargo install toml-cli
toml-validate ~/.sov-cli.toml
```

**Issue:** "Service timeout"
**Solution:** Increase timeout or verify service availability:
```bash
# Increase timeout
sov-cli --timeout 120 search "query"

# Check service
curl -I http://127.0.0.1:8889
```

---

## Advanced Usage Tips

### Output Format Control

Control output format for scripting:

```bash
# JSON output (machine-readable)
sov-cli --output json search "query"

# Plain text output (human-readable)
sov-cli --output plain search "query"
```

### Shell Completion

Enable shell completion for better UX:

```bash
# Generate completion
sov-cli completion bash > /etc/bash_completion.d/sov-cli

# Reload shell
source ~/.bashrc
```

### Batch Processing

Process multiple inputs efficiently:

```bash
# Batch search
for query in "rust" "python" "javascript"; do
  sov-cli search "$query" --output json >> results.json
done
```

---

## Common Issues and Solutions

### Issue: "Config file not found"

**Solution:** Create default configuration:
```bash
cat > ~/.sov-cli.toml << EOF
search_url = "http://127.0.0.1:8889"
compute_port = 8083
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8088
request_timeout = 30
EOF
```

### Issue: "Port already in use"

**Solution:** Change port configuration:
```bash
sov-cli config --key compute_port --value 9000
```

### Issue: "Network timeout"

**Solution:** Increase timeout:
```bash
sov-cli --timeout 120 search "query"
```

---

## Next Steps

- Explore the [CLI Reference](CLI_REFERENCE.md) for complete command documentation
- Read the [Architecture Guide](../ARCHITECTURE.md) for system design details
- Check [Release Notes](RELEASE_NOTES_v2.1.0.md) for latest features

---

**Additional Resources:**

- **GitHub Issues:** Report bugs and request features
- **GitHub Discussions:** Ask questions and share knowledge
- **Documentation:** [docs/](./) directory for more guides

---

**Version:** 2.1.0
**Last Updated:** 2026-04-23
