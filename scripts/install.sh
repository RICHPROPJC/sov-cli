#!/usr/bin/env bash
# install.sh — Automated Installation Script for sov-cli
#
# This script automates the installation of sov-cli on Linux, macOS, and WSL.
# It handles Rust toolchain detection, binary compilation, system-wide installation,
# shell completion setup, and provides comprehensive error handling.
#
# Usage:
#   ./scripts/install.sh                    # Install with default settings
#   ./scripts/install.sh --help             # Show help
#   ./scripts/install.sh --local            # Install to ~/.local/bin (no sudo)
#   ./scripts/install.sh --skip-completions # Skip shell completion setup
#
# Environment Variables:
#   SOV_CLI_INSTALL_DIR  Custom installation directory
#   SOV_CLI_SKIP_RUST_CHECK  Skip Rust toolchain detection (not recommended)

set -e

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Script configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
BINARY_NAME="sov-cli"
VERSION="2.1.0"

# Installation options
INSTALL_DIR="/usr/local/bin"
USE_SUDO=true
SKIP_COMPLETIONS=false
FORCE_INSTALL=false

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --help|-h)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --help, -h              Show this help message"
            echo "  --local                 Install to ~/.local/bin (no sudo required)"
            echo "  --dir DIR               Install to specific directory"
            echo "  --skip-completions      Skip shell completion setup"
            echo "  --force                 Skip confirmation prompts"
            echo ""
            echo "Environment Variables:"
            echo "  SOV_CLI_INSTALL_DIR     Override installation directory"
            echo "  SOV_CLI_SKIP_RUST_CHECK Skip Rust toolchain check (not recommended)"
            echo ""
            echo "Examples:"
            echo "  $0                      # Install to /usr/local/bin"
            echo "  $0 --local              # Install to ~/.local/bin"
            echo "  $0 --dir ~/bin          # Install to ~/bin"
            exit 0
            ;;
        --local)
            INSTALL_DIR="$HOME/.local/bin"
            USE_SUDO=false
            shift
            ;;
        --dir)
            INSTALL_DIR="$2"
            shift 2
            ;;
        --skip-completions)
            SKIP_COMPLETIONS=true
            shift
            ;;
        --force|-f)
            FORCE_INSTALL=true
            shift
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            echo "Use --help for usage information"
            exit 1
            ;;
    esac
done

# Allow environment variable override
if [ -n "$SOV_CLI_INSTALL_DIR" ]; then
    INSTALL_DIR="$SOV_CLI_INSTALL_DIR"
fi

# Detect OS
detect_os() {
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        if [[ -f /proc/version ]] && grep -qi "microsoft\|wsl" /proc/version; then
            echo "wsl"
        else
            echo "linux"
        fi
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        echo "macos"
    elif [[ "$OSTYPE" == "cygwin" ]] || [[ "$OSTYPE" == "msys" ]]; then
        echo "windows"
    else
        echo "unknown"
    fi
}

OS=$(detect_os)

# Print header
echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║              sov-cli v${VERSION} Installation                   ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo ""

# Error handler
error_exit() {
    echo -e "${RED}ERROR: $1${NC}" >&2
    echo ""
    echo "Installation failed. Please fix the issue and try again."
    exit 1
}

# Success message
success_msg() {
    echo -e "${GREEN}✓ $1${NC}"
}

# Warning message
warning_msg() {
    echo -e "${YELLOW}⚠ $1${NC}"
}

# Info message
info_msg() {
    echo -e "${BLUE}ℹ $1${NC}"
}

# Step 1: Verify OS compatibility
echo -e "${BLUE}Step 1: Detecting Operating System${NC}"
if [[ "$OS" == "unknown" ]]; then
    error_exit "Unsupported operating system: $OSTYPE"
fi
success_msg "Detected OS: $OS"

# Step 2: Check Rust toolchain
if [[ "$SOV_CLI_SKIP_RUST_CHECK" != "1" ]]; then
    echo ""
    echo -e "${BLUE}Step 2: Checking Rust Toolchain${NC}"

    if ! command -v rustc &> /dev/null; then
        warning_msg "Rust toolchain not found!"
        echo ""
        echo "Rust is required to build sov-cli. You can install it by running:"
        echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        echo ""
        read -p "Would you like to install Rust now? [y/N] " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
            source $HOME/.cargo/env
            if ! command -v rustc &> /dev/null; then
                error_exit "Rust installation failed. Please install manually."
            fi
            success_msg "Rust installed successfully"
        else
            error_exit "Rust is required to build sov-cli. Please install it first."
        fi
    else
        RUST_VERSION=$(rustc --version)
        success_msg "Rust found: $RUST_VERSION"
    fi

    # Check cargo
    if ! command -v cargo &> /dev/null; then
        error_exit "cargo not found. Please ensure Rust is properly installed."
    fi
fi

# Step 3: Build release binary
echo ""
echo -e "${BLUE}Step 3: Building sov-cli${NC}"
info_msg "Building release binary with LTO and strip optimization..."

cd "$PROJECT_ROOT"

if ! cargo build --release 2>&1; then
    error_exit "Build failed. Please check the error messages above."
fi

BINARY_PATH="$PROJECT_ROOT/target/release/$BINARY_NAME"

if [[ ! -f "$BINARY_PATH" ]]; then
    error_exit "Binary not found at $BINARY_PATH"
fi

BINARY_SIZE=$(du -h "$BINARY_PATH" | cut -f1)
success_msg "Binary built: $BINARY_PATH ($BINARY_SIZE)"

# Verify binary works
if ! "$BINARY_PATH" --version &> /dev/null; then
    error_exit "Binary verification failed. The executable may be corrupted."
fi
success_msg "Binary verification passed"

# Step 4: Determine installation directory
echo ""
echo -e "${BLUE}Step 4: Preparing Installation${NC}"

# Check if install directory exists, create if needed
if [[ ! -d "$INSTALL_DIR" ]]; then
    info_msg "Creating installation directory: $INSTALL_DIR"
    if $USE_SUDO; then
        sudo mkdir -p "$INSTALL_DIR" || error_exit "Failed to create $INSTALL_DIR"
    else
        mkdir -p "$INSTALL_DIR" || error_exit "Failed to create $INSTALL_DIR"
    fi
fi

# Check if we need sudo
if [[ -w "$INSTALL_DIR" ]]; then
    USE_SUDO=false
fi

# Step 5: Install binary
echo ""
echo -e "${BLUE}Step 5: Installing Binary${NC}"
info_msg "Installing to: $INSTALL_DIR"

if $USE_SUDO; then
    if ! sudo cp "$BINARY_PATH" "$INSTALL_DIR/$BINARY_NAME"; then
        error_exit "Failed to copy binary to $INSTALL_DIR"
    fi
    sudo chmod +x "$INSTALL_DIR/$BINARY_NAME"
else
    if ! cp "$BINARY_PATH" "$INSTALL_DIR/$BINARY_NAME"; then
        error_exit "Failed to copy binary to $INSTALL_DIR"
    fi
    chmod +x "$INSTALL_DIR/$BINARY_NAME"
fi

success_msg "Binary installed: $INSTALL_DIR/$BINARY_NAME"

# Step 6: Generate and install shell completions
if [[ "$SKIP_COMPLETIONS" == false ]]; then
    echo ""
    echo -e "${BLUE}Step 6: Installing Shell Completions${NC}"

    # Generate completions
    COMPLETIONS_DIR="$PROJECT_ROOT/target/completions"
    mkdir -p "$COMPLETIONS_DIR"

    info_msg "Generating shell completion scripts..."

    # Generate bash completion
    if "$INSTALL_DIR/$BINARY_NAME" completions bash > "$COMPLETIONS_DIR/sov-cli.bash" 2>/dev/null; then
        success_msg "Bash completion generated"

        # Install bash completion
        if [[ -d "/usr/share/bash-completion/completions" ]]; then
            if $USE_SUDO; then
                sudo cp "$COMPLETIONS_DIR/sov-cli.bash" "/usr/share/bash-completion/completions/sov-cli" 2>/dev/null && \
                    success_msg "Bash completion installed to system"
            fi
        elif [[ -d "$HOME/.bash_completion.d" ]]; then
            cp "$COMPLETIONS_DIR/sov-cli.bash" "$HOME/.bash_completion.d/sov-cli" 2>/dev/null && \
                success_msg "Bash completion installed to ~/.bash_completion.d/"
        fi
    fi

    # Generate zsh completion
    if "$INSTALL_DIR/$BINARY_NAME" completions zsh > "$COMPLETIONS_DIR/_sov-cli" 2>/dev/null; then
        success_msg "Zsh completion generated"

        # Install zsh completion
        if [[ -d "$HOME/.zsh/completion" ]]; then
            cp "$COMPLETIONS_DIR/_sov-cli" "$HOME/.zsh/completion/" 2>/dev/null && \
                success_msg "Zsh completion installed to ~/.zsh/completion/"
        elif [[ -d "/usr/share/zsh/vendor-completions" ]]; then
            if $USE_SUDO; then
                sudo cp "$COMPLETIONS_DIR/_sov-cli" "/usr/share/zsh/vendor-completions/_sov-cli" 2>/dev/null && \
                    success_msg "Zsh completion installed to system"
            fi
        elif [[ -d "/usr/local/share/zsh/site-functions" ]]; then
            if $USE_SUDO; then
                sudo cp "$COMPLETIONS_DIR/_sov-cli" "/usr/local/share/zsh/site-functions/_sov-cli" 2>/dev/null && \
                    success_msg "Zsh completion installed to system"
            fi
        fi
    fi

    # Generate fish completion
    if "$INSTALL_DIR/$BINARY_NAME" completions fish > "$COMPLETIONS_DIR/sov-cli.fish" 2>/dev/null; then
        success_msg "Fish completion generated"

        # Install fish completion
        if [[ -d "$HOME/.config/fish/completions" ]]; then
            cp "$COMPLETIONS_DIR/sov-cli.fish" "$HOME/.config/fish/completions/" 2>/dev/null && \
                success_msg "Fish completion installed to ~/.config/fish/completions/"
        fi
    fi
else
    echo ""
    warning_msg "Shell completions skipped (--skip-completions flag)"
fi

# Step 7: Print installation summary
echo ""
echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║                  Installation Complete!                    ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo ""
success_msg "sov-cli v${VERSION} has been installed successfully!"
echo ""
echo "Installation Details:"
echo "  Binary:     $INSTALL_DIR/$BINARY_NAME"
echo "  Version:    $VERSION"
echo "  Size:       $BINARY_SIZE"
echo ""

# Check if INSTALL_DIR is in PATH
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    warning_msg "Installation directory not in PATH!"
    echo ""
    echo "Add the following to your shell profile (~/.bashrc, ~/.zshrc, etc.):"
    echo ""
    case $(basename "$SHELL") in
        bash)
            echo "  export PATH=\"\$PATH:$INSTALL_DIR\""
            ;;
        zsh)
            echo "  export PATH=\"\$PATH:$INSTALL_DIR\""
            ;;
        fish)
            echo "  fish_add_path $INSTALL_DIR"
            ;;
        *)
            echo "  export PATH=\"\$PATH:$INSTALL_DIR\""
            ;;
    esac
    echo ""
    echo "Then restart your shell or run:"
    echo "  source ~/.bashrc   # for bash"
    echo "  source ~/.zshrc    # for zsh"
else
    success_msg "Installation directory is already in PATH"
fi

echo ""
echo "Quick Start:"
echo "  $BINARY_NAME --help      Show help"
echo "  $BINARY_NAME version     Show version"
echo "  $BINARY_NAME doctor      Run health check"
echo "  $BINARY_NAME config      Configure settings"
echo ""

# Verify installation
if command -v "$BINARY_NAME" &> /dev/null; then
    success_msg "Installation verified - '$BINARY_NAME' command is available!"
else
    warning_msg "'$BINARY_NAME' command not found in current PATH"
    echo "You may need to restart your shell or update PATH as shown above."
fi

echo ""
echo "For more information, visit: https://github.com/sov-matrix/sov-cli"
