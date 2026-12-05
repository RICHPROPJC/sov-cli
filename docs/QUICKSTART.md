# Quick Start Guide — sov-cli

**sov-cli** (Sovereign CLI) is a universal agent adapter that provides a unified command-line interface for multiple AI services including OpenAI, GitHub Models, HuggingFace, Web Search, and Vision providers. It streamlines AI-powered workflows with a single, consistent tool.

---

## 1. Installation

### Option A: Binary Download (Recommended)

1. Download the latest release for your platform:
   - **Linux x86_64**: `sov-cli-linux-x86_64`
   - **Linux ARM64**: `sov-cli-linux-arm64` (for GB10, Raspberry Pi, etc.)

2. Make it executable:
   ```bash
   chmod +x sov-cli-linux-*
   mv sov-cli-linux-* sov-cli
   ```

3. (Optional) Add to your PATH:
   ```bash
   sudo mv sov-cli /usr/local/bin/
   ```

### Option B: Install via Cargo

```bash
cargo install sov-cli
```

---

## 2. First Steps

Verify your installation:

```bash
./sov-cli --version
```

Check available commands:

```bash
./sov-cli --help
```

Run system diagnostics:

```bash
./sov-cli doctor
```

---

## 3. Basic Usage

### 3.1 Web Search

Search the web and get AI-powered answers:

```bash
./sov-cli search "latest Rust programming features"
```

### 3.2 Compute

Generate text, code, or analysis:

```bash
./sov-cli compute "Explain async/await in Rust with examples"
```

### 3.3 Vision

Analyze images from local files or URLs:

```bash
./sov-cli vision photo.jpg --prompt "Describe this image"
```

```bash
./sov-cli vision https://example.com/sign.png --prompt "Extract text from this image"
```

### 3.4 Act (Shell Command Execution)

Execute shell commands with timeout control:

```bash
./sov-cli act "find /home -name '*.pdf' -size +10M"
```

---

## 4. Configuration

### 4.1 Set Configuration Values

Configure sov-cli settings:

```bash
# Set SearXNG search URL
./sov-cli config --key search_url --value http://localhost:8889

# Set compute model port
./sov-cli config --key compute_port --value 8083

# Set request timeout
./sov-cli config --key request_timeout --value 60
```

**Supported Keys:**
- `search_url` - SearXNG instance URL
- `compute_port` - Compute service port (1-65535)
- `vision_see_port` - Vision see mode port (1-65535)
- `vision_ocr_port` - Vision OCR mode port (1-65535)
- `vision_agent_port` - Vision agent mode port (1-65535)
- `request_timeout` - Request timeout in seconds (1-3600)

### 4.2 View Current Configuration

```bash
./sov-cli config
```

### 4.3 Validate Configuration

```bash
./sov-cli config-validate
```

---

## 5. Common Options

| Flag | Description |
|------|-------------|
| `--port <PORT>` | Override model port for compute/vision |
| `--timeout <SECONDS>` | Request timeout in seconds |
| `--config <PATH>` | Path to config file |
| `--json` | Output as formatted JSON |
| `--quiet` | Suppress non-essential output |
| `--output <FORMAT>` | Output format: json or plain |
| `--help` | Show help for any command |

---

## 6. Where to Learn More

- **README.md**: Project overview and architecture
- **CLI_REFERENCE.md**: Complete command reference
- **examples/**: Sample scripts and use cases
- **CONTRIBUTING.md**: Contribution guidelines

---

## 7. Troubleshooting

### Issue: "Connection timeout" or "Connection refused"

**Solution**: Check your service endpoints are accessible. Use `sov-cli doctor` to diagnose.

### Issue: ARM64 binary doesn't run on x86_64

**Solution**: Ensure you downloaded the correct architecture. Use `uname -m` to check your system.

### Issue: Permission denied when running binary

**Solution**: Make the binary executable: `chmod +x sov-cli`

### Issue: "Invalid configuration key"

**Solution**: Check supported keys with `sov-cli config --help`. Valid keys are: search_url, compute_port, vision_see_port, vision_ocr_port, vision_agent_port, request_timeout.

---

## 8. Next Steps

1. Explore the `examples/` directory for advanced use cases
2. Read `CLI_REFERENCE.md` for detailed command documentation
3. Run `sov-cli doctor --verbose` for detailed system diagnostics
4. Join the community and contribute!

---

**Version**: 2.1.0 | **Last Updated**: 2026-04-23
