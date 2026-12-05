# Frequently Asked Questions (FAQ)

**Last Updated:** 2026-04-23
**Version:** 2.1.0

This document answers the most common questions about sov-cli. If you don't find what you're looking for, check [TUTORIALS.md](TUTORIALS.md) or [SUPPORT.md](../SUPPORT.md).

---

## Table of Contents

1. [What is sov-cli and what does it do?](#what-is-sov-cli-and-what-does-it-do)
2. [How is it different from curl/httpie/wget?](#how-is-it-different-from-curlhttpiewget)
3. [What AI providers are supported?](#what-ai-providers-are-supported)
4. [How do I configure my API key?](#how-do-i-configure-my-api-key)
5. [Can I use sov-cli without an AI provider?](#can-i-use-sov-cli-without-an-ai-provider)
6. [How does the vision analysis work?](#how-does-the-vision-analysis-work)
7. [What are the system requirements?](#what-are-the-system-requirements)
8. [How do I update sov-cli?](#how-do-i-update-sov-cli)
9. [Is my data sent to third parties?](#is-my-data-sent-to-third-parties)
10. [How do I contribute?](#how-do-i-contribute)
11. [Where can I get help?](#where-can-i-get-help)
12. [Does it work behind a proxy/VPN?](#does-it-work-behind-a-proxyvpn)
13. [Can I use sov-cli in scripts/automation?](#can-i-use-sov-cli-in-scriptsautomation)
14. [How do I uninstall sov-cli?](#how-do-i-uninstall-sov-cli)
15. [Why does sov-cli need network access?](#why-does-sov-cli-need-network-access)

---

## What is sov-cli and what does it do?

**sov-cli** is a universal agent adapter CLI tool that bridges different AI providers, search engines, and developer tools through a unified command-line interface. It enables:

- **AI-powered workflows** — Query multiple AI providers (OpenAI, Anthropic, DeepSeek, Bailian, Kimi) with consistent syntax
- **Universal search** — Search across web, GitHub repositories, and Hugging Face models from one tool
- **Vision analysis** — Analyze images with OCR, scene understanding, and agent-based reasoning
- **Developer operations** — Clone repos, download models, execute shell commands, manage files
- **Extensible tools** — Register custom tools and build complex automation pipelines

Think of sov-cli as a "swiss army knife" for AI-assisted development and research tasks. Unlike traditional HTTP tools, sov-cli understands context, processes results intelligently, and can chain multiple operations together.

**See also:** [ARCHITECTURE.md](../ARCHITECTURE.md) for technical details, [TUTORIALS.md](TUTORIALS.md) for usage examples.

---

## How is it different from curl/httpie/wget?

While curl, httpie, and wget are excellent HTTP tools, sov-cli serves a different purpose:

| Feature | curl/httpie/wget | sov-cli |
|---------|------------------|---------|
| **Primary purpose** | HTTP requests/file downloads | AI-assisted workflows & operations |
| **Output processing** | Raw text/binary | Structured data with AI reasoning |
| **Authentication** | Manual headers/bearer tokens | Provider-specific config management |
| **Search capabilities** | None (requires API calls) | Built-in web, GitHub, HF search |
| **Vision analysis** | None | 3 backends: see, ocr, agent |
| **Tool ecosystem** | None | Extensible tool registration system |
| **Context awareness** | None | Maintains conversation context |

**When to use curl/httpie/wget:**
- Simple HTTP requests to known endpoints
- Downloading files from direct URLs
- Testing API endpoints manually
- One-off requests without AI processing

**When to use sov-cli:**
- Searching and analyzing GitHub repositories
- Discovering and downloading Hugging Face models
- AI-powered research with web search
- Vision analysis with multiple backends
- Complex multi-step workflows

**See also:** [COMPARISON.md](COMPARISON.md) for detailed feature comparison.

---

## What AI providers are supported?

sov-cli supports the following AI providers out of the box:

### Officially Supported

| Provider | Models | Status |
|----------|--------|--------|
| **OpenAI** | GPT-4, GPT-3.5-turbo | ✅ Full support |
| **Anthropic** | Claude 3 Opus/Sonnet/Haiku | ✅ Full support |
| **DeepSeek** | deepseek-chat, deepseek-coder | ✅ Full support |
| **Bailian** | qwen-plus, qwen-turbo | ✅ Full support |
| **Moonshot (Kimi)** | moonshot-v1-8k/32k/128k | ✅ Full support |

### Configuration

Each provider requires:
1. API key (set via `sov-cli config set <provider>.api_key <key>`)
2. Optional: custom endpoint URL
3. Optional: model selection

**Example:**
```bash
sov-cli config set openai.api_key sk-...
sov-cli config set anthropic.api_key sk-ant-...
```

**See also:** [CONFIG_REFERENCE.md](CONFIG_REFERENCE.md) for all provider options.

---

## How do I configure my API key?

There are three ways to configure API keys, in order of precedence:

### 1. CLI Flags (Highest Precedence)
```bash
sov-cli search --api-key sk-... "query"
```

### 2. Environment Variables
```bash
export OPENAI_API_KEY=sk-...
export ANTHROPIC_API_KEY=sk-ant-...
sov-cli search "query"
```

### 3. Configuration File (Lowest Precedence)
```bash
# Interactive config management
sov-cli config set openai.api_key sk-...

# Or edit ~/.config/sov-cli/sovereign.toml directly
```

**Config file location:**
- Linux: `~/.config/sov-cli/sovereign.toml`
- macOS: `~/Library/Application Support/sov-cli/sovereign.toml`
- Windows: `%APPDATA%\sov-cli\sovereign.toml`

**Security notes:**
- API keys are stored in plain text in the config file
- Set appropriate file permissions: `chmod 600 ~/.config/sov-cli/sovereign.toml`
- Never commit API keys to version control
- Use environment variables for CI/CD pipelines

**See also:** [ADVANCED_CONFIG.md](ADVANCED_CONFIG.md) for config best practices.

---

## Can I use sov-cli without an AI provider?

**Yes!** Many sov-cli tools work without any AI provider:

### Tools That Work Offline

| Tool | Functionality | Requires AI |
|------|---------------|-------------|
| `local` | File operations (read, write, list) | ❌ No |
| `shell` | Execute shell commands | ❌ No |
| `github` | Clone repos, list files, basic info | ❌ No* |
| `hf` | List models, download files | ❌ No* |
| `sys` | System info, health checks | ❌ No |
| `search` | Web search results | ❌ No* |
| `compute` | Run computations | ✅ Yes |
| `vision` | Image analysis | ✅ Yes |

* These tools can fetch data without AI, but AI enhances the results (filtering, summarization, analysis).

### Example: No-AI Workflow
```bash
# Clone a repo without AI
sov-cli github clone https://github.com/user/repo

# List files without AI
sov-cli local list ./repo

# Download model without AI
sov-cli hf download gpt2 --file config.json
```

**See also:** [TUTORIALS.md](TUTORIALS.md) for no-AI workflow examples.

---

## How does the vision analysis work?

sov-cli provides **three vision backends** for different use cases:

### 1. See Backend (`--vision-backend see`)
- **Purpose:** General image understanding and description
- **Best for:** Scene analysis, object detection, image descriptions
- **Provider:** Uses configured AI provider's vision API
- **Example:**
  ```bash
  sov-cli vision see image.jpg "Describe this image"
  ```

### 2. OCR Backend (`--vision-backend ocr`)
- **Purpose:** Extract text from images
- **Best for:** Screenshots, scanned documents, signs, receipts
- **Provider:** Uses Tesseract or cloud OCR service
- **Example:**
  ```bash
  sov-cli vision ocr screenshot.png
  ```

### 3. Agent Backend (`--vision-backend agent`)
- **Purpose:** Complex reasoning with visual context
- **Best for:** Charts, diagrams, UI analysis, multi-step reasoning
- **Provider:** Uses agent-based reasoning with vision
- **Example:**
  ```bash
  sov-cli vision agent chart.png "Analyze trends in this chart"
  ```

### Auto-Detection
If no backend is specified, sov-cli auto-selects based on the prompt:
- Keywords like "text", "read", "extract" → OCR
- Keywords like "analyze", "compare", "reason" → Agent
- Default → See

**See also:** [ADVANCED_CONFIG.md](ADVANCED_CONFIG.md) for backend configuration, [TUTORIALS.md](TUTORIALS.md) for vision workflows.

---

## What are the system requirements?

### Minimum Requirements

| Component | Minimum | Recommended |
|-----------|---------|-------------|
| **OS** | Linux kernel 5.4+, macOS 11+, Windows 10+ | Latest stable |
| **Architecture** | x86_64 (AMD64) | x86_64 or ARM64 |
| **RAM** | 512 MB | 2 GB+ |
| **Disk** | 50 MB binary | 200 MB+ with cache |
| **Network** | Internet connection | Broadband |

### Dependencies

**Required:**
- None (static binary, no external dependencies)

**Optional (for enhanced features):**
- **libxdo-dev** (Linux) — For desktop automation features
- **Tesseract** — For offline OCR backend
- **Git** — For github clone operations
- **Rust toolchain** — For building from source

### Installation Methods

1. **Pre-built binary** (recommended): Download from [Releases](https://github.com/sov-matrix/sov-cli/releases)
2. **Cargo install:** `cargo install sov-cli`
3. **Docker:** Use official Dockerfile
4. **Build from source:** Requires Rust 1.70+

**Verification:**
```bash
sov-cli doctor
```

This command checks system health and reports missing dependencies.

**See also:** [INSTALL.md](../INSTALL.md) for detailed installation instructions.

---

## How do I update sov-cli?

### Pre-built Binary Users

```bash
# Check current version
sov-cli version

# Download latest release
curl -sSL https://github.com/sov-matrix/sov-cli/releases/latest/download/sov-cli-linux-amd64 -o /tmp/sov-cli
chmod +x /tmp/sov-cli

# Replace binary (adjust path as needed)
sudo mv /tmp/sov-cli /usr/local/bin/sov-cli

# Verify update
sov-cli version
```

### Cargo Install Users

```bash
# Update to latest version
cargo install sov-cli --force

# Or update all Cargo-installed tools
cargo install sov-cli --force
```

### Docker Users

```bash
# Pull latest image
docker pull sovcli/sov-cli:latest

# Or rebuild from source
docker build -t sov-cli:latest .
```

### Check for Updates

sov-cli will notify you if a newer version is available when you run commands. To check manually:

```bash
sov-cli version --check
```

### Migration Notes

- **v2.0.x → v2.1.0:** Config file format compatible, no migration needed
- **v1.x → v2.x:** Breaking changes — see [MIGRATION.md](MIGRATION.md)

**See also:** [RELEASE_NOTES_v2.1.0.md](RELEASE_NOTES_v2.1.0.md) for changelog.

---

## Is my data sent to third parties?

### Data Flow Summary

| Operation | Data Sent | Destination | Purpose |
|-----------|-----------|-------------|---------|
| `local` tool | None | Local disk | File operations only |
| `shell` tool | None | Local system | Command execution only |
| `github` tool | Repo URLs/queries | GitHub API | Repo operations |
| `hf` tool | Model names/queries | Hugging Face API | Model operations |
| `search` tool | Search queries | Search engines | Web search |
| `compute` tool | Prompts + context | Configured AI provider | AI computations |
| `vision` tool | Images + prompts | Configured AI provider | Vision analysis |

### Privacy Guarantees

✅ **No telemetry** — sov-cli does not send usage statistics or analytics
✅ **No phone home** — No connections to sov-cli servers except for updates
✅ **Local-only operation** — Many tools work entirely offline
✅ **Config stays local** — Your API keys and config never leave your machine

### Data Shared with Third Parties

❗ **AI Providers:** When using `compute` or `vision` tools, your prompts and any provided context are sent to the configured AI provider (OpenAI, Anthropic, etc.) per their privacy policy.
❗ **Search Engines:** When using `search` tool, queries are sent to the configured search engine.
❗ **GitHub/HuggingFace:** When using `github` or `hf` tools, requests go to their public APIs.

### Recommendations

- Review privacy policies of configured AI providers
- Use environment variables for API keys in CI/CD
- Avoid sending sensitive data to AI providers
- Use `--quiet` flag to reduce output logging

**See also:** [PRIVACY.md](PRIVACY.md) for detailed privacy policy.

---

## How do I contribute?

We welcome contributions! Here's how to get started:

### Quick Start

1. **Fork the repository**
   ```bash
   git clone https://github.com/YOUR_USERNAME/sov-cli.git
   cd sov-cli
   ```

2. **Set up development environment**
   ```bash
   ./scripts/dev_setup.sh
   ```

3. **Create a feature branch**
   ```bash
   git checkout -b feature/my-feature
   ```

4. **Make changes and test**
   ```bash
   cargo test
   cargo clippy
   cargo fmt
   ```

5. **Submit a pull request**
   - Describe your changes clearly
   - Link related issues
   - Ensure CI passes

### Contribution Areas

- **Bug fixes** — Check [GitHub Issues](https://github.com/sov-matrix/sov-cli/issues)
- **New tools** — See [CONTRIBUTING_GUIDE.md](CONTRIBUTING_GUIDE.md) for tool registration
- **Documentation** — Improvements to docs, tutorials, examples
- **Tests** — Increase test coverage (currently 241 tests)
- **Performance** — Optimizations and benchmarks

### Code Standards

- Follow Rust style guidelines (`cargo fmt`)
- Pass clippy checks (`cargo clippy`)
- Write tests for new features
- Update documentation as needed
- Keep changelog updated

### Getting Help

- **GitHub Issues:** Bug reports and feature requests
- **GitHub Discussions:** Questions and community discussion
- **Discord/Matrix:** Real-time chat (see [SUPPORT.md](../SUPPORT.md))

**See also:** [CONTRIBUTING.md](../CONTRIBUTING.md), [CONTRIBUTING_GUIDE.md](CONTRIBUTING_GUIDE.md)

---

## Where can I get help?

### Self-Service Resources

| Resource | Content | Link |
|----------|---------|------|
| **FAQ** | This document — common questions | [FAQ.md](FAQ.md) |
| **Tutorials** | Step-by-step usage guides | [TUTORIALS.md](TUTORIALS.md) |
| **Architecture** | Technical design docs | [ARCHITECTURE.md](../ARCHITECTURE.md) |
| **Config Reference** | All config options | [CONFIG_REFERENCE.md](CONFIG_REFERENCE.md) |
| **Examples** | Working code examples | `examples/` directory |

### Community Support

| Channel | Response Time | Best For |
|---------|---------------|----------|
| **GitHub Issues** | 1-3 days | Bug reports, feature requests |
| **GitHub Discussions** | 1-2 days | Questions, ideas |
| **Email** | 2-5 days | support@sov-matrix.dev |
| **Discord/Matrix** | Real-time | Chat, quick questions |

### Troubleshooting

Run the health check first:
```bash
sov-cli doctor
```

This checks:
- ✅ Config file validity
- ✅ API key configuration
- ✅ Network connectivity
- ✅ Optional dependencies

Common issues:
- **"API key not found"** → Run `sov-cli config set <provider>.api_key <key>`
- **"Network error"** → Check proxy settings and network connection
- **"Config file corrupted"** → Delete `~/.config/sov-cli/sovereign.toml` and reconfigure
- **"Command not found"** → Ensure sov-cli is in your PATH

**See also:** [SUPPORT.md](../SUPPORT.md) for full support policy.

---

## Does it work behind a proxy/VPN?

**Yes!** sov-cli respects standard proxy configuration:

### Environment Variables

```bash
# HTTP proxy
export HTTP_PROXY=http://proxy.example.com:8080
export HTTPS_PROXY=http://proxy.example.com:8080

# No proxy for certain hosts
export NO_PROXY=localhost,127.0.0.1,.local.com

# Use with sov-cli
sov-cli search "test query"
```

### VPN Considerations

✅ **Fully compatible** with VPNs
✅ **No special configuration** needed
⚠️ **Some AI providers** may block VPN IPs (rate limiting, geo-blocking)

If you encounter VPN-related issues:
- Try different VPN endpoint
- Use provider's direct API endpoint
- Check provider's VPN policy

### Custom Endpoints

If you need to use a custom API endpoint (e.g., corporate proxy, self-hosted):

```bash
# Set custom endpoint for provider
sov-cli config set openai.endpoint https://api.custom.com/v1
```

**See also:** [ADVANCED_CONFIG.md](ADVANCED_CONFIG.md) for proxy and endpoint configuration.

---

## Can I use sov-cli in scripts/automation?

**Yes!** sov-cli is designed for scriptability:

### Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Config error |
| 3 | Network error |
| 4 | API error |
| 5 | Tool error |

### Script-Friendly Features

```bash
# Quiet mode (minimal output)
sov-cli --quiet search "query"

# JSON output for parsing
sov-cli --output json github list org/repo

# Check exit code
sov-cli search "query"
if [ $? -eq 0 ]; then
  echo "Success"
fi

# Non-interactive mode
sov-cli --non-interactive compute "analyze this data"
```

### CI/CD Integration

```yaml
# Example GitHub Actions
- name: Run sov-cli analysis
  env:
    OPENAI_API_KEY: ${{ secrets.OPENAI_API_KEY }}
  run: |
    sov-cli --quiet compute "Review this PR"
```

### Automation Patterns

```bash
# Batch processing
for file in *.jpg; do
  sov-cli vision ocr "$file" > "${file%.jpg}.txt"
done

# Conditional execution
if sov-cli search "rust patterns" --quiet; then
  echo "Search successful"
fi

# Pipeline integration
git diff | sov-cli compute "Review these changes"
```

**See also:** [TUTORIALS.md](TUTORIALS.md) for automation examples.

---

## How do I uninstall sov-cli?

### Remove Binary

```bash
# If installed to /usr/local/bin
sudo rm /usr/local/bin/sov-cli

# If installed via Cargo
cargo uninstall sov-cli

# If installed via install script
sudo rm /usr/local/bin/sov-cli
```

### Remove Configuration

```bash
# Remove config directory
rm -rf ~/.config/sov-cli/

# Or on macOS
rm -rf ~/Library/Application\ Support/sov-cli/

# Or on Windows
rmdir /s %APPDATA%\sov-cli
```

### Remove Cache (Optional)

```bash
# Remove cache directory
rm -rf ~/.cache/sov-cli/
```

### Docker Cleanup

```bash
# Remove images
docker rmi sovcli/sov-cli:latest

# Remove containers
docker rm -v $(docker ps -a -q -f ancestor=sovcli/sov-cli)
```

### Verify Removal

```bash
# Should return "command not found"
sov-cli version

# Check for remaining files
find ~ -name "*sov-cli*" 2>/dev/null
```

**Note:** Uninstalling sov-cli does not revoke API keys or affect your accounts with AI providers.

---

## Why does sov-cli need network access?

### Required Network Operations

| Tool | Network Access Required | Purpose |
|------|------------------------|---------|
| `search` | ✅ Yes | Query search engines, fetch results |
| `github` | ✅ Yes | Access GitHub API, clone repos |
| `hf` | ✅ Yes | Access HuggingFace API, download models |
| `compute` | ✅ Yes | Call AI provider APIs |
| `vision` | ✅ Yes | Upload images to vision APIs |
| `local` | ❌ No | File operations only |
| `shell` | ❌ No | Command execution only |
| `sys` | ❌ No | System info only |

### Update Checks

sov-cli checks for updates by default (can be disabled):

```bash
# Disable update checks
sov-cli config set updates.enabled false
```

### Offline Mode

For completely offline operation, avoid tools that require network:

```bash
# These work offline
sov-cli local list .
sov-cli shell echo "hello"
sov-cli sys info

# These require network
sov-cli search "query"  # ❌ Requires network
sov-cli compute "analyze"  # ❌ Requires network
```

**See also:** [PRIVACY.md](PRIVACY.md) for what data is transmitted.

---

## Still Have Questions?

- 📖 Check [TUTORIALS.md](TUTORIALS.md) for detailed usage guides
- 🔍 Search [GitHub Issues](https://github.com/sov-matrix/sov-cli/issues)
- 💬 Ask in [GitHub Discussions](https://github.com/sov-matrix/sov-cli/discussions)
- 📧 Email [support@sov-matrix.dev](mailto:support@sov-matrix.dev)

**Last updated:** 2026-04-23
**Document version:** 2.1.0
