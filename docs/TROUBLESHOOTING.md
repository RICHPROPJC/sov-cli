# Troubleshooting Guide

This guide helps you diagnose and resolve common issues with sov-cli. Each section includes error examples, causes, and step-by-step solutions.

---

## Table of Contents

1. [Installation Issues](#installation-issues)
2. [Configuration Problems](#configuration-problems)
3. [API Key and Provider Issues](#api-key-and-provider-issues)
4. [Network Problems](#network-problems)
5. [Vision Backend Failures](#vision-backend-failures)
6. [Compute Tool Issues](#compute-tool-issues)
7. [Performance Problems](#performance-problems)
8. [File and Permission Issues](#file-and-permission-issues)
9. [Collecting Debug Logs](#collecting-debug-logs)
10. [When and How to Report Bugs](#when-and-how-to-report-bugs)

---

## Installation Issues

### "command not found: sov-cli"

**Symptom:**
```bash
$ sov-cli --version
bash: sov-cli: command not found
```

**Causes:**
- sov-cli not installed
- Not in PATH
- Installed to non-standard location

**Solutions:**

1. **Verify installation:**
```bash
cargo install --list | grep sov-cli
```

2. **Check PATH:**
```bash
echo $PATH | tr ':' '\n' | grep -E '(cargo|\.local|usr)'
```

3. **Add to PATH (if needed):**
```bash
# Add to ~/.bashrc or ~/.zshrc
export PATH="$HOME/.cargo/bin:$PATH"
```

4. **Reinstall if missing:**
```bash
cargo install sov-cli --locked
```

### "Permission denied" when running sov-cli

**Symptom:**
```bash
$ sov-cli doctor
bash: /usr/local/bin/sov-cli: Permission denied
```

**Causes:**
- Binary not executable
- Wrong permissions

**Solutions:**

1. **Make executable:**
```bash
chmod +x ~/.cargo/bin/sov-cli
# Or if installed to /usr/local/bin
sudo chmod +x /usr/local/bin/sov-cli
```

2. **Check ownership:**
```bash
ls -l $(which sov-cli)
# Should show -rwxr-xr-x
```

### Rust toolchain issues

**Symptom:**
```bash
$ cargo install sov-cli
error: no default toolchain configured
```

**Causes:**
- Rust not installed
- Rustup not initialized

**Solutions:**

1. **Install Rust:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

2. **Verify installation:**
```bash
rustc --version
cargo --version
```

3. **Update toolchain:**
```bash
rustup update
rustup default stable
```

---

## Configuration Problems

### "Config error: invalid TOML"

**Symptom:**
```json
{"status": "error", "error": "Config error: failed to parse configuration"}
```

**Causes:**
- Syntax errors in `.sov-cli.toml`
- Invalid data types
- Malformed arrays or tables

**Common mistakes:**
```toml
# ❌ Missing quotes
search_url = http://localhost:8889

# ❌ Invalid array format
targets = local:127.0.0.1

# ❌ Wrong table syntax
[targets.local]
    "127.0.0.1"  # Keys need values
```

**Correct format:**
```toml
# ✅ Proper syntax
search_url = "http://localhost:8889"

[targets]
local = "127.0.0.1"
```

**Solutions:**

1. **Validate TOML:**
```bash
# Use online validator or cargo-toml
cargo install cargo-toml
cargo toml -- validate ~/.sov-cli.toml
```

2. **Check for common errors:**
```bash
# Check for unbalanced quotes
grep -n '"' ~/.sov-cli.toml

# Check for unbalanced brackets
grep -n '\[|\]' ~/.sov-cli.toml
```

3. **Reset to defaults:**
```bash
mv ~/.sov-cli.toml ~/.sov-cli.toml.bak
sov-cli doctor  # Will use defaults
```

### "Config error: port cannot be zero"

**Symptom:**
```json
{"status": "error", "error": "compute_port cannot be zero"}
```

**Causes:**
- Port set to 0 in config
- Invalid port number (>65535)

**Solutions:**

1. **Check port values:**
```bash
grep 'port' ~/.sov-cli.toml
```

2. **Use valid port range (1-65535):**
```toml
# ✅ Valid ports
compute_port = 8087
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8088
```

### "Config error: search_url must start with http:// or https://"

**Symptom:**
```json
{"status": "error", "error": "search_url must start with http:// or https://, got: ftp://example.com"}
```

**Causes:**
- Using non-HTTP protocol
- Missing protocol

**Solutions:**

```toml
# ❌ Invalid
search_url = "localhost:8889"
search_url = "ftp://search.example.com"

# ✅ Valid
search_url = "http://127.0.0.1:8889"
search_url = "https://search.example.com"
```

### Configuration precedence confusion

**Issue:** Settings not applying as expected

**Precedence order (highest to lowest):**
1. CLI flags (`--port`, `--timeout`)
2. Environment variables (`SOV_CLI_PORT`, `SOV_CLI_TIMEOUT`)
3. Config file (`~/.sov-cli.toml`)
4. Default values

**Diagnostic command:**
```bash
sov-cli doctor --verbose
```

---

## API Key and Provider Issues

### "Authentication failed: invalid API key"

**Symptom:**
```json
{"status": "error", "error": "Authentication failed: invalid API key"}
```

**Causes:**
- Wrong API key
- Expired key
- Key from wrong provider

**Solutions:**

1. **Verify key format:**
```bash
# Keys typically start with provider identifier
sk-ant-...        # Anthropic
gsk_...           # Groq
ollama            # Ollama (no key needed)
```

2. **Test key manually:**
```bash
curl https://api.anthropic.com/v1/messages \
  -H "x-api-key: $ANTHROPIC_API_KEY" \
  -H "anthropic-version: 2023-06-01"
```

3. **Check environment variable:**
```bash
echo $ANTHROPIC_API_KEY  # Should show key, not empty
```

### "Rate limit exceeded"

**Symptom:**
```json
{"status": "error", "error": "Rate limit exceeded. Try again in 60 seconds."}
```

**Causes:**
- Too many requests
- Tier limit reached

**Solutions:**

1. **Wait and retry:**
```bash
# Use exponential backoff
sleep 60 && sov-cli compute "retry prompt"
```

2. **Check quota:**
```bash
# Visit provider dashboard
# Anthropic: console.anthropic.com
# Groq: console.groq.com
```

3. **Implement rate limiting:**
```bash
# Add delay between requests in scripts
sleep 1  # 1 second delay
```

### Wrong provider selected

**Symptom:** Request goes to wrong endpoint

**Solutions:**

1. **Check current config:**
```bash
sov-cli config show
```

2. **Set provider explicitly:**
```bash
sov-cli config set provider anthropic
# or
sov-cli compute "prompt" --provider anthropic
```

---

## Network Problems

### "Connection refused"

**Symptom:**
```json
{"status": "error", "error": "Network error: Connection refused (os error 111)"}
```

**Causes:**
- Service not running
- Wrong port
- Firewall blocking

**Solutions:**

1. **Check if service is running:**
```bash
# For compute service
ss -tlnp | grep 8087

# For vision services
ss -tlnp | grep -E '8086|8088'

# Or using netstat
netstat -an | grep LISTEN | grep -E '8086|8087|8088'
```

2. **Test connection manually:**
```bash
curl http://127.0.0.1:8087/v1/models
# Should return JSON with available models
```

3. **Check firewall:**
```bash
# Linux
sudo ufw status
sudo firewall-cmd --list-ports

# macOS
sudo pfctl -s rules
```

4. **Verify port configuration:**
```bash
sov-cli config show | grep port
```

### "Connection timeout"

**Symptom:**
```json
{"status": "error", "error": "Network error: Connection timed out"}
```

**Causes:**
- Service overloaded
- Network latency
- Timeout too short

**Solutions:**

1. **Increase timeout:**
```bash
sov-cli compute "prompt" --timeout 120
# Or in config
# request_timeout = 120
```

2. **Check server health:**
```bash
curl -m 5 http://127.0.0.1:8087/health
# Or
curl -m 5 http://127.0.0.1:8087/v1/models
```

3. **Monitor system resources:**
```bash
top -p $(pgrep -f "port 8087")
# Check CPU/memory usage
```

### Proxy/VPN issues

**Symptom:** Connections fail behind proxy

**Solutions:**

1. **Set proxy environment variables:**
```bash
export HTTP_PROXY=http://proxy.example.com:8080
export HTTPS_PROXY=http://proxy.example.com:8080
export NO_PROXY=localhost,127.0.0.1
```

2. **Configure in config file:**
```toml
# May not be directly supported, use env vars
```

3. **Test proxy connectivity:**
```bash
curl -x http://proxy.example.com:8080 https://api.anthropic.com
```

---

## Vision Backend Failures

### "Unknown mode 'X'. Use: see, ocr, agent"

**Symptom:**
```json
{"status": "error", "error": "Tool error in 'vision': Unknown mode 'analyze'. Use: see, ocr, agent"}
```

**Causes:**
- Typo in mode name
- Invalid mode

**Valid modes:**
- `see` - General image description
- `ocr` - Text extraction
- `agent` - UI automation

**Solutions:**

```bash
# ❌ Wrong
sov-cli vision image.png --mode analyze

# ✅ Correct
sov-cli vision image.png --mode see
sov-cli vision image.png --mode ocr
sov-cli vision image.png --mode agent
```

### "Failed to read image file"

**Symptom:**
```json
{"status": "error", "error": "Tool error in 'vision': Failed to read image file 'test.png': No such file"}
```

**Causes:**
- File doesn't exist
- Wrong path
- Permission denied

**Solutions:**

1. **Verify file exists:**
```bash
ls -l test.png
file test.png
```

2. **Use absolute path:**
```bash
sov-cli vision /full/path/to/image.png --mode see
```

3. **Check permissions:**
```bash
chmod +r image.png
```

### "Vision service not responding"

**Symptom:**
```json
{"status": "error", "error": "HTTP request failed: connection refused"}
```

**Causes:**
- Vision backend not running
- Wrong port for mode

**Port mapping:**
- `see`: port 8086
- `ocr`: port 8086
- `agent`: port 8088

**Solutions:**

1. **Check which services are running:**
```bash
ss -tlnp | grep -E '8086|8088'
```

2. **Start vision services:**
```bash
# Example (depends on your setup)
ollama run vision-model &
```

3. **Verify port configuration:**
```bash
sov-cli config show | grep vision
```

---

## Compute Tool Issues

### "Failed to parse response JSON"

**Symptom:**
```json
{"status": "error", "error": "Network error: Failed to parse response JSON: expected value"}
```

**Causes:**
- API returning non-JSON
- Truncated response
- Server error

**Solutions:**

1. **Test API directly:**
```bash
curl http://127.0.0.1:8087/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{"model":"test","messages":[{"role":"user","content":"hi"}]}'
```

2. **Check server logs:**
```bash
journalctl -u compute-service -f
# Or
tail -f /var/log/compute.log
```

3. **Verify model is loaded:**
```bash
curl http://127.0.0.1:8087/v1/models
```

### "No content in response"

**Symptom:**
```json
{"status": "success", "response": "[no content]"}
```

**Causes:**
- Empty model output
- Model filtering response
- API error with empty body

**Solutions:**

1. **Try with different prompt:**
```bash
sov-cli compute "Say hello"
```

2. **Check model is actually working:**
```bash
curl http://127.0.0.1:8087/v1/chat/completions \
  -d '{"model":"default","messages":[{"role":"user","content":"test"}],"max_tokens":10}'
```

3. **Increase max_tokens if configured:**
```bash
# May need to restart service with different config
```

### Streaming issues

**Symptom:**
```json
{"status": "error", "error": "Network error: Stream error: unexpected end of file"}
```

**Causes:**
- Connection dropped mid-stream
- Server not supporting streaming properly

**Solutions:**

1. **Use non-streaming mode:**
```bash
sov-cli compute "prompt" --no-stream
```

2. **Check connection stability:**
```bash
ping -c 10 127.0.0.1
```

3. **Reduce prompt complexity:**
```bash
# Shorter prompts are less likely to timeout
```

---

## Performance Problems

### Slow startup (>500ms)

**Symptoms:**
- sov-cli takes >500ms to show help
- Noticeable delay before command execution

**Causes:**
- Large config file
- Plugin loading
- DNS resolution

**Solutions:**

1. **Benchmark startup:**
```bash
hyperfine 'sov-cli --help'
# Or with time
time sov-cli --help
```

2. **Check config size:**
```bash
wc -l ~/.sov-cli.toml
# Should be <100 lines typically
```

3. **Disable unnecessary features:**
```toml
# Remove unused tools or targets
```

### High memory usage

**Symptoms:**
- sov-cli using >500MB RSS
- Memory growing with usage

**Causes:**
- Large responses
- Memory leak
- Caching

**Solutions:**

1. **Measure memory usage:**
```bash
/usr/bin/time -v sov-cli compute "test"
# Look for "Maximum resident set size"
```

2. **Check for memory leaks:**
```bash
# Run multiple times and monitor
watch -n 1 'ps aux | grep sov-cli'
```

3. **Clear cache:**
```bash
rm -rf ~/.cache/sov-cli
```

### Slow responses from services

**Symptom:** API calls taking >30 seconds

**Solutions:**

1. **Increase timeout:**
```bash
sov-cli compute "prompt" --timeout 120
```

2. **Check server load:**
```bash
htop
# Look for CPU/memory saturation
```

3. **Optimize prompt:**
```bash
# Shorter, focused prompts are faster
```

---

## File and Permission Issues

### "Permission denied" when reading files

**Symptom:**
```json
{"status": "error", "error": "File not found: Permission denied (os error 13)"}
```

**Solutions:**

1. **Check file permissions:**
```bash
ls -l file.txt
# Should show -rw-r--r-- or better
```

2. **Fix permissions:**
```bash
chmod +r file.txt
```

3. **Run with appropriate user:**
```bash
# Don't use sudo unless necessary
# Instead, fix file ownership
chown $USER:$USER file.txt
```

### "No such file or directory"

**Symptom:**
```json
{"status": "error", "error": "File not found: /path/to/file.txt"}
```

**Solutions:**

1. **Verify path:**
```bash
ls -l /path/to/file.txt
# Or use tab completion
```

2. **Use relative path correctly:**
```bash
# From correct directory
cd /path/to
sov-cli read file.txt
```

3. **Check for typos:**
```bash
# Use tab completion
sov-cli read file<TAB>
```

### Config file permission issues

**Symptom:** Cannot save config

**Solutions:**

1. **Check config file permissions:**
```bash
ls -l ~/.sov-cli.toml
```

2. **Fix permissions:**
```bash
chmod 600 ~/.sov-cli.toml  # Read/write for owner only
```

3. **Check directory permissions:**
```bash
ls -ld ~
# Should show drwxr-xr-x or better
```

---

## Collecting Debug Logs

### Enable verbose output

```bash
# All commands support --verbose or -v
sov-cli --verbose compute "test"
sov-cli -v doctor
```

### Capture full error output

```bash
# Redirect both stdout and stderr
sov-cli compute "test" 2>&1 | tee output.log
```

### System diagnostic information

```bash
# Collect all relevant info
{
  echo "=== sov-cli version ==="
  sov-cli --version

  echo "=== System info ==="
  uname -a

  echo "=== Rust version ==="
  rustc --version
  cargo --version

  echo "=== Config ==="
  sov-cli config show

  echo "=== Health check ==="
  sov-cli doctor

  echo "=== Network ==="
  ss -tlnp | grep -E '8086|8087|8088'

} > diagnostic.log 2>&1
```

### Check service logs

```bash
# Systemd services
journalctl -u sov-cli-compute -n 50
journalctl -u sov-cli-vision -n 50

# Or service logs
tail -n 50 /var/log/sov-cli/*.log
```

---

## When and How to Report Bugs

### When to report

**Report bugs for:**
- Crashes or panics
- Data loss
- Security vulnerabilities
- Incorrect results
- Performance regressions

**Don't report:**
- User errors (wrong syntax)
- Configuration issues (fixable)
- Third-party service outages

### Before reporting

1. **Search existing issues:**
```bash
# Check GitHub Issues
# https://github.com/sov-matrix/sov-cli/issues
```

2. **Verify it's a bug:**
```bash
# Try to reproduce
# Test with minimal example
# Check if it works on latest version
```

3. **Collect information:**
```bash
# Run diagnostic script (see above)
# Save error messages
# Note steps to reproduce
```

### How to report

1. **Use GitHub Issues:**
```
Title: [Bug] Brief description

**Environment:**
- OS: Linux/macOS/Windows
- sov-cli version: 2.1.0
- Rust version: 1.x.x

**Steps to reproduce:**
1. Run command: ...
2. With config: ...
3. Observe error: ...

**Expected behavior:**
What should happen

**Actual behavior:**
What actually happens

**Error message:**
Paste full error here

**Additional context:**
- diagnostic.log attached
- config file (sanitized)
```

2. **Or use support channels:**
- Email: support@sov-matrix.dev
- GitHub Discussions: for questions

### Security vulnerabilities

**Don't use public issues for security bugs.**

Email: security@sov-matrix.dev
Or follow SECURITY.md

---

## Quick Reference Diagnostic Commands

```bash
# Health check
sov-cli doctor

# Show configuration
sov-cli config show

# Test compute service
curl http://127.0.0.1:8087/v1/models

# Test vision service
curl http://127.0.0.1:8086/v1/models

# Check ports
ss -tlnp | grep -E '8086|8087|8088'

# Verify installation
which sov-cli
sov-cli --version

# Check config syntax
cat ~/.sov-cli.toml

# Test with verbose
sov-cli -v compute "test"

# Full diagnostic
{ sov-cli doctor; sov-cli config show; ss -tlnp; } 2>&1 | tee diag.log
```

---

## Common Error Messages Index

| Error Message | Section |
|--------------|---------|
| "command not found" | [Installation Issues](#installation-issues) |
| "Permission denied" | [Installation Issues](#installation-issues) |
| "Config error: invalid TOML" | [Configuration Problems](#configuration-problems) |
| "port cannot be zero" | [Configuration Problems](#configuration-problems) |
| "Authentication failed" | [API Key and Provider Issues](#api-key-and-provider-issues) |
| "Rate limit exceeded" | [API Key and Provider Issues](#api-key-and-provider-issues) |
| "Connection refused" | [Network Problems](#network-problems) |
| "Connection timeout" | [Network Problems](#network-problems) |
| "Unknown mode" | [Vision Backend Failures](#vision-backend-failures) |
| "Failed to read image file" | [Vision Backend Failures](#vision-backend-failures) |
| "Failed to parse response JSON" | [Compute Tool Issues](#compute-tool-issues) |
| "No content in response" | [Compute Tool Issues](#compute-tool-issues) |
| "File not found" | [File and Permission Issues](#file-and-permission-issues) |

---

For more help, see:
- [FAQ.md](FAQ.md) - Frequently asked questions
- [CONFIG_REFERENCE.md](CONFIG_REFERENCE.md) - Configuration options
- [ARCHITECTURE.md](ARCHITECTURE.md) - Technical architecture
- GitHub Issues: https://github.com/sov-matrix/sov-cli/issues
