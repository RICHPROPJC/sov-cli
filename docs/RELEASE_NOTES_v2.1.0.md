# Release Notes — sov-cli v2.1.0

**Release Date:** 2026-04-23
**Version:** 2.1.0

---

## 🎉 Overview

sov-cli v2.1.0 is a major feature release that transforms the CLI into a **universal agent adapter**. This release integrates support for vision models, web agents, GitHub automation, and Hugging Face models — all through a unified command-line interface.

### 📊 By the Numbers

- ✅ **Build Status:** Clean — 0 errors, 0 warnings
- 🧪 **Test Coverage:** 241 tests passing (0 failed, 0 ignored)
- 📝 **Lines of Code:** ~7,874
- 🏗️ **Architecture:** Modular agent-based design with 6 core tools

---

## ✨ What's New

### 🔍 Multi-Model Support

**Vision Agents:** Process images with CLIP, BLIP, and other vision-language models
```bash
sov-cli vision analyze "path/to/image.jpg" "Describe this scene"
```

**Web Agents:** Automate web browsing and content extraction
```bash
sov-cli web search "latest Rust best practices"
sov-cli web fetch "https://example.com" --extract
```

**GitHub Automation:** Interact with repositories and issues
```bash
sov-cli github search "repo:rust-lang/rust label:bug"
sov-cli github issue get 12345
```

**Hugging Face Integration:** Access 100k+ AI models
```bash
sov-cli hf download "gpt2" --local-dir ./models
```

### 🛠️ New CLI Features

| Feature | Description |
|---------|-------------|
| `sov-cli version` | Display version and build info |
| `sov-cli config-validate` | Verify configuration syntax |
| `sov-cli doctor --verbose` | Extended health-check diagnostics |
| `--quiet` | Silent mode (errors only) |
| `--output <format>` | Structured output (json, plain) |
| Shell Completions | Bash/Zsh/Fish auto-completion |

### 🧪 Enhanced Testing

- **241 integration tests** covering all core functionality
- **17 CLI entry point tests** in `main.rs` for command dispatch validation
- **SovaError typed error system** — structured error types across all modules (cmd/, runtime/, tools/, sys/) for improved debugging
- Property-based testing for configuration parsing
- Cross-platform tests (Linux, macOS, ARM64)

### 🏗️ Release Infrastructure

- **Dual licensing:** MIT + Apache-2.0 (see LICENSE-MIT and LICENSE-APACHE)
- **OSS standards compliance:** SECURITY.md, issue templates, PR template, CODE_OF_CONDUCT.md, rust-toolchain.toml
- **ARM64 cross-compilation:** `scripts/build_arm64.sh`
- **Automated release:** `scripts/release.sh` with checksums
- **CI/CD pipeline:** GitHub Actions workflow
- **Documentation:** Quickstart guide, API reference, examples

---

## 📦 Installation

### Binary Download (Recommended)

**Linux (x86_64):**
```bash
wget https://github.com/YOUR_USERNAME/sov-cli/releases/download/v2.1.0/sov-cli-linux-x86_64
chmod +x sov-cli-linux-x86_64
sudo mv sov-cli-linux-x86_64 /usr/local/bin/sov-cli
```

**Linux (ARM64):**
```bash
wget https://github.com/YOUR_USERNAME/sov-cli/releases/download/v2.1.0/sov-cli-linux-aarch64
chmod +x sov-cli-linux-aarch64
sudo mv sov-cli-linux-aarch64 /usr/local/bin/sov-cli
```

**Verify integrity:**
```bash
sha256sum -c sov-cli.sha256
```

### Cargo Install

```bash
cargo install sov-cli --version 2.1.0
```

---

## 🔄 Upgrading from v2.0

### Breaking Changes

**None** — v2.1.0 is backward compatible with v2.0.

### Configuration Migration

If you have a v2.0 config file, it will work with v2.1.0. New features have sensible defaults:

```toml
# New optional settings (auto-detected if omitted)
[features]
vision = true       # Enable vision tools
web = true          # Enable web automation
github = true       # Enable GitHub integration
huggingface = true  # Enable Hugging Face tools
```

### Recommended Post-Upgrade Steps

1. **Verify installation:**
   ```bash
   sov-cli --version
   sov-cli doctor
   ```

2. **Validate config:**
   ```bash
   sov-cli config-validate
   ```

3. **Enable shell completions:**
   ```bash
   # Bash
   echo 'source <(sov-cli completions bash)' >> ~/.bashrc

   # Zsh
   echo 'source <(sov-cli completions zsh)' >> ~/.zshrc
   ```

---

## 📚 Documentation

- **Quickstart:** [docs/QUICKSTART.md](QUICKSTART.md)
- **Full CLI Reference:** [docs/CLI_REFERENCE.md](CLI_REFERENCE.md)
- **Examples:** [examples/](../examples/)
- **Contributing:** [CONTRIBUTING.md](../CONTRIBUTING.md)

---

## 🐛 Known Limitations

| Issue | Workaround |
|-------|-----------|
| Vision models require ~2GB RAM | Use `--quiet` to reduce memory |
| ARM64 builds must be cross-compiled | Run `scripts/build_arm64.sh` |
| Hugging Face downloads can be slow | Use `hf download --local-dir` for caching |
| Shell completions not auto-loaded | Manually source in `.bashrc`/`.zshrc` |

---

## 🙏 Acknowledgments

Built with:
- **Rust** — Performance and safety
- **Tokio** — Async runtime
- **Clap** — CLI parsing
- **Reqwest** — HTTP client
- **Serde** — Serialization

Special thanks to the open-source community for the amazing AI/ML ecosystem.

---

## 📝 Full Changelog

See [CHANGELOG.md](../CHANGELOG.md) for detailed commit history.

---

**Release prepared by:** Hermes Brain (GLM-5.1)
**Build verified:** 2026-04-23 10:00 UTC
**Git tag:** `v2.1.0`
