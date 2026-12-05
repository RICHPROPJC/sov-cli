# Cross-Platform Compatibility Guide

**Version:** 2.1.0
**Last Updated:** 2026-04-23

This document provides comprehensive information about sov-cli's cross-platform compatibility, including supported platforms, known limitations, installation instructions, and platform-specific considerations.

---

## Table of Contents

1. [Supported Platforms](#supported-platforms)
2. [Platform-Specific Limitations](#platform-specific-limitations)
3. [Installation by Platform](#installation-by-platform)
4. [Cross-Compilation](#cross-compilation)
5. [File System Differences](#file-system-differences)
6. [Shell Command Compatibility](#shell-command-compatibility)
7. [Desktop Integration](#desktop-integration)
8. [Known Issues and Workarounds](#known-issues-and-workarounds)
9. [Testing on Different Platforms](#testing-on-different-platforms)

---

## Supported Platforms

sov-cli is designed to work across multiple operating systems and architectures. Here's the current support matrix:

### Tier 1: Fully Supported

| Platform | Architecture | Status | Notes |
|----------|--------------|--------|-------|
| **Linux** | x86_64 (AMD64) | ✅ Full Support | Primary development platform |
| **Linux** | aarch64 (ARM64) | ✅ Full Support | Tested on GB10, Raspberry Pi 4+ |
| **macOS** | x86_64 (Intel) | ✅ Full Support | macOS 11+ (Big Sur) |
| **macOS** | arm64 (Apple Silicon) | ✅ Full Support | M1/M2/M3 chips, macOS 11+ |

### Tier 2: Best Effort

| Platform | Architecture | Status | Notes |
|----------|--------------|--------|-------|
| **Windows** | x86_64 | ✅ Supported | WSL2 recommended, native works |
| **Windows** | aarch64 | ⚠️ Experimental | Requires Windows 11 on ARM |
| **FreeBSD** | x86_64 | ⚠️ Experimental | Community tested |

### Platform Details

#### Linux
- **Distributions**: Ubuntu 20.04+, Debian 11+, Fedora 35+, Arch Linux, Alpine 3.15+
- **Required**: glibc 2.17+ or musl 1.2+
- **Desktop**: X11 or Wayland with libxdo for automation features

#### macOS
- **Versions**: macOS 11 (Big Sur) or later
- **Required**: Xcode Command Line Tools
- **Desktop**: Supported via Cocoa APIs

#### Windows
- **Versions**: Windows 10 (build 19041+) or Windows 11
- **Recommended**: Windows Subsystem for Linux (WSL2)
- **Native**: Works with MSVC toolchain via Rust support
- **Limitations**: Desktop automation requires WSL

---

## Platform-Specific Limitations

### Desktop Automation

The `desktop` feature flag provides screenshot and automation capabilities:

| Platform | Feature | Status | Alternative |
|----------|---------|--------|-------------|
| Linux | Screenshots | ✅ Full | scrot, ImageMagick |
| Linux | Automation | ✅ Full | xdotool, ydotool |
| macOS | Screenshots | ✅ Full | screencapture, ImageMagick |
| macOS | Automation | ✅ Full | AppleScript |
| Windows (Native) | Screenshots | ❌ No | Use WSL or external tools |
| Windows (Native) | Automation | ❌ No | Use WSL or AutoHotkey |
| Windows (WSL) | Screenshots | ⚠️ Limited | Requires X11 forwarding |
| Windows (WSL) | Automation | ⚠️ Limited | Requires X11 forwarding |

**Note**: Desktop features are opt-in via `--features desktop` during build.

### Shell Command Execution

The `shell` tool behavior varies by platform:

| Platform | Shell | Command Syntax | Notes |
|----------|-------|----------------|-------|
| Linux/macOS | sh/bash | POSIX-compliant | Default: `sh -c` |
| WSL | bash | POSIX-compliant | Uses Linux subsystem |
| Windows (Native) | cmd.exe | Windows syntax | Requires escaping |
| Windows (PowerShell) | powershell | PowerShell syntax | Different escaping |

**Recommendation**: Use WSL on Windows for consistent POSIX behavior.

---

## Installation by Platform

### Linux

#### Using Cargo (Recommended)

```bash
# Install Rust toolchain if not present
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build and install
cargo install sov-cli --features desktop

# Or build from source
git clone https://github.com/sov-matrix/sov-cli.git
cd sov-cli
cargo install --path . --features desktop
```

#### Using Pre-built Binary

```bash
# Download latest release
wget https://github.com/sov-matrix/sov-cli/releases/latest/download/sov-cli-linux-x86_64.tar.gz
tar -xzf sov-cli-linux-x86_64.tar.gz
sudo mv sov-cli /usr/local/bin/

# For ARM64
wget https://github.com/sov-matrix/sov-cli/releases/latest/download/sov-cli-linux-aarch64.tar.gz
tar -xzf sov-cli-linux-aarch64.tar.gz
sudo mv sov-cli /usr/local/bin/
```

#### System Requirements

- glibc 2.17+ (most distributions)
- libxdo-dev for desktop features (Ubuntu: `sudo apt install libxdo-dev`)
- OpenSSL 1.1+ or LibreSSL 3+

### macOS

#### Using Homebrew

```bash
brew install sov-matrix/sov-cli/sov-cli
```

#### Using Cargo

```bash
# Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build with desktop features
cargo install sov-cli --features desktop
```

#### Using Pre-built Binary

```bash
# Intel (x86_64)
curl -L https://github.com/sov-matrix/sov-cli/releases/latest/download/sov-cli-macos-x86_64.tar.gz -o sov-cli.tar.gz
tar -xzf sov-cli.tar.gz
sudo mv sov-cli /usr/local/bin/

# Apple Silicon (arm64)
curl -L https://github.com/sov-matrix/sov-cli/releases/latest/download/sov-cli-macos-aarch64.tar.gz -o sov-cli.tar.gz
tar -xzf sov-cli.tar.gz
sudo mv sov-cli /usr/local/bin/
```

#### System Requirements

- macOS 11 (Big Sur) or later
- Xcode Command Line Tools: `xcode-select --install`
- No additional dependencies for desktop features

### Windows

#### Using WSL2 (Recommended)

```powershell
# Enable WSL
wsl --install

# Inside WSL Ubuntu:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install sov-cli --features desktop
```

#### Using Native Windows

```powershell
# Install Rust from https://rustup.rs/
# Then in PowerShell or Command Prompt:

cargo install sov-cli
```

**Note**: Desktop features are not available natively on Windows. Use WSL2 for full functionality.

#### System Requirements

- Windows 10 build 19041+ or Windows 11
- For WSL: WSL2 with Ubuntu or Debian
- Visual Studio Build Tools 2022 (for native builds)

---

## Cross-Compilation

### Building for Different Targets

#### Prerequisites

```bash
# Install additional targets
rustup target add x86_64-unknown-linux-musl
rustup target add aarch64-unknown-linux-gnu
rustup target add x86_64-pc-windows-msvc
rustup target add x86_64-apple-darwin
rustup target add aarch64-apple-darwin
```

#### Cross-Compilation Matrix

| Host Platform | Target Platform | Toolchain | Status |
|---------------|-----------------|-----------|--------|
| Linux (x86_64) | Linux (ARM64) | gcc-aarch64 | ✅ Easy |
| Linux (x86_64) | Windows (x86_64) | mingw64 | ✅ Easy |
| Linux (x86_64) | macOS (x86_64) | osxcross | ⚠️ Complex |
| macOS (x86_64) | Linux (x86_64) | - | ✅ Easy |
| macOS (arm64) | Linux (ARM64) | - | ✅ Easy |

#### Linux to ARM64 (GB10)

```bash
# Install cross-toolchain
sudo apt install gcc-aarch64-linux-gnu

# Build
cargo build --release --target aarch64-unknown-linux-gnu
```

See [GB10_ARM64_BUILD.md](GB10_ARM64_BUILD.md) for detailed instructions.

#### Linux to Windows

```bash
# Install MinGW
sudo apt install mingw-w64

# Build
cargo build --release --target x86_64-pc-windows-msvc
```

#### Using Cross (Alternative)

```bash
# Install cross
cargo install cross

# Build for any target
cross build --release --target aarch64-unknown-linux-gnu
```

---

## File System Differences

### Path Separators

| Platform | Separator | Example | Handling |
|----------|-----------|---------|----------|
| Linux/macOS | `/` | `/home/user/file.txt` | Native |
| Windows | `\` | `C:\Users\file.txt` | Auto-converted |
| URLs | `/` | `https://example.com/file` | Native |

**Note**: sov-cli automatically handles path conversion. Always use forward slashes in configuration files—they work on all platforms.

### Path Length Limits

| Platform | Max Path Length | Notes |
|----------|-----------------|-------|
| Linux | 4096 bytes | Rarely an issue |
| macOS | 1024 bytes | Can be hit with deep nesting |
| Windows | 260 chars (default) | Use `\\?\` prefix for longer paths |
| Windows 10+ | 32,767 chars | Requires registry setting |

**Workaround for Windows**:

```powershell
# Enable long paths (requires admin)
New-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem" -Name "LongPathsEnabled" -Value 1 -PropertyType DWORD -Force
```

### File Permissions

| Platform | Executable Bit | Symlinks | Case Sensitivity |
|----------|----------------|----------|------------------|
| Linux | Required for binaries | Supported | Case-sensitive |
| macOS | Optional | Supported | Case-preserving, case-insensitive |
| Windows | Ignored | Supported (admin) | Case-insensitive |

**Best Practices**:
- Use `chmod +x` for scripts on Linux/macOS
- Avoid case-only differences in filenames
- Test symlinks on target platform before deployment

### Line Endings

| Platform | Line Ending | Git Config |
|----------|-------------|------------|
| Linux/macOS | LF (`\n`) | `git config --global core.autocrlf input` |
| Windows | CRLF (`\r\n`) | `git config --global core.autocrlf true` |

**Recommendation**: Set `.gitattributes`:
```
* text=auto eol=lf
*.sh text eol=lf
*.bat text eol=crlf
```

---

## Shell Command Compatibility

### Shell Tool Behavior

The `shell` tool executes commands differently based on platform:

#### Linux/macOS/WSL

```bash
# Uses sh -c by default
sov-cli shell "ls -la | grep '.txt'"

# Shebang scripts work natively
sov-cli shell "./myscript.sh"
```

#### Windows Native

```powershell
# Uses cmd.exe /C
sov-cli shell "dir"

# PowerShell requires explicit call
sov-cli shell "powershell -Command Get-Process"
```

### Escaping Rules

| Platform | Single Quotes | Double Quotes | Backslashes |
|----------|---------------|---------------|-------------|
| sh/bash | Literal | Interpolate | Escape char |
| cmd.exe | Literal | Literal | Literal |
| PowerShell | Literal | Interpolate | Escape char |

**Cross-Platform Tip**: Use single quotes for literal strings:
```bash
# Works everywhere (when using sh/bash)
sov-cli shell 'echo "hello world"'
```

### Environment Variables

| Platform | Syntax | Example |
|----------|--------|---------|
| Linux/macOS | `VAR=value` | `export PATH=/usr/bin` |
| Windows (cmd) | `set VAR=value` | `set PATH=C:\bin` |
| Windows (PowerShell) | `$env:VAR="value"` | `$env:PATH="C:\bin"` |
| WSL | Linux syntax | `export PATH=/usr/bin` |

---

## Desktop Integration

### Screenshots

#### Linux (X11/Wayland)

```bash
# Requires libxdo-dev
cargo build --release --features desktop
sov-cli desktop screenshot --output screen.png
```

**Dependencies**:
- Debian/Ubuntu: `sudo apt install libxdo-dev`
- Fedora: `sudo dnf install libXdo-devel`
- Arch: `sudo pacman -S xdotool`

#### macOS

```bash
# Built-in, no extra dependencies
cargo build --release --features desktop
sov-cli desktop screenshot --output screen.png
```

#### Windows (WSL)

```bash
# Requires X11 forwarding
export DISPLAY=:0
sov-cli desktop screenshot --output screen.png
```

**Note**: Native Windows screenshot support is not available. Use WSL or external tools like PowerToys.

### Automation

The `desktop` tool supports keyboard/mouse automation:

| Platform | Status | Notes |
|----------|--------|-------|
| Linux (X11) | ✅ Full | xdotool backend |
| Linux (Wayland) | ⚠️ Limited | ydotool, requires permissions |
| macOS | ✅ Full | Cocoa backend |
| Windows | ❌ No | Not supported |

---

## Known Issues and Workarounds

### Linux

#### Issue: Wayland Permission Denied

**Error**: `Failed to connect to display`

**Workaround**:
```bash
# For ydotool on Wayland
sudo usermod -aG input $USER
# Log out and back in
```

#### Issue: glibc Version Too Old

**Error**: `version 'GLIBC_2.29' not found`

**Workaround**: Build with musl for older systems:
```bash
cargo build --release --target x86_64-unknown-linux-musl
```

### macOS

#### Issue: Cannot Verify Developer

**Error**: `sov-cli cannot be opened because the developer cannot be verified`

**Workaround**:
```bash
xattr -cr /Applications/sov-cli
# Or: System Preferences → Security & Privacy → Open Anyway
```

#### Issue: Missing Xcode Tools

**Error**: `xcrun: error: invalid active developer path`

**Workaround**:
```bash
xcode-select --install
```

### Windows

#### Issue: Desktop Features Not Working

**Symptoms**: Screenshots/automation fail silently

**Workaround**: Use WSL2:
```powershell
wsl --install -d Ubuntu
```

#### Issue: Long Path Names

**Error**: `The file name(s) would be too long`

**Workaround**:
```powershell
# Enable long paths (Windows 10 1607+)
New-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem" -Name "LongPathsEnabled" -Value 1 -PropertyType DWORD -Force
```

#### Issue: PowerShell Execution Policy

**Error**: `cannot be loaded because running scripts is disabled`

**Workaround**:
```powershell
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
```

### Cross-Platform

#### Issue: Line Ending Conflicts

**Symptoms**: Scripts fail with `syntax error`

**Workaround**:
```bash
# Convert CRLF to LF
dos2unix script.sh

# Or use git attributes
git config --global core.autocrlf input
```

#### Issue: Symlinks in Git

**Symptoms**: Symlinks become files on Windows

**Workaround**:
```bash
# Enable symlinks in Git (requires Developer Mode on Windows 10)
git config --global core.symlinks true
```

---

## Testing on Different Platforms

### Local Testing Matrix

Before releasing, test on representative platforms:

| Platform | Architecture | Test Environment |
|----------|--------------|------------------|
| Ubuntu 22.04 | x86_64 | GitHub Actions (CI) |
| Ubuntu 22.04 | ARM64 | GB10 or equivalent |
| macOS 13 | x86_64 | GitHub Actions (CI) |
| macOS 14 | arm64 | M1/M2 Mac |
| Windows 11 | x86_64 | GitHub Actions (CI) |
| Windows 11 | x86_64 | WSL2 Ubuntu |

### Automated Testing

Use GitHub Actions matrix:

```yaml
strategy:
  matrix:
    os: [ubuntu-latest, macos-latest, windows-latest]
    rust: [stable]
    include:
      - os: ubuntu-latest
        target: x86_64-unknown-linux-gnu
      - os: ubuntu-latest
        target: aarch64-unknown-linux-gnu
```

### Manual Testing Checklist

- [ ] Binary executes without errors
- [ ] `sov-cli --help` displays correctly
- [ ] `sov-cli doctor` passes all checks
- [ ] `sov-cli version` shows correct version
- [ ] Shell tool works with basic commands
- [ ] File operations work (read/write)
- [ ] Desktop features work (if applicable)
- [ ] Configuration file loads correctly
- [ ] API calls succeed (with valid keys)

---

## Additional Resources

- [ARCHITECTURE.md](ARCHITECTURE.md) - Technical architecture
- [INSTALL.md](../README.md#installation) - Installation instructions
- [GB10_ARM64_BUILD.md](GB10_ARM64_BUILD.md) - ARM64 specific build guide
- [TROUBLESHOOTING.md](TROUBLESHOOTING.md) - Common issues and solutions

---

**Document Version:** 1.0
**Last Reviewed:** 2026-04-23
**Maintainer:** sov-matrix development team
