#!/usr/bin/env bash
# dev_setup.sh — Development Environment Setup Script for sov-cli
#
# This script automates the setup of a complete development environment for
# contributing to sov-cli. It installs Rust toolchain, required components,
# optional system dependencies, development tools, and verifies the setup.
#
# Usage:
#   ./scripts/dev_setup.sh [--skip-tests] [--minimal]
#
# Options:
#   --skip-tests    Skip running tests after setup
#   --minimal      Install only essential tools (no tarpaulin, hyperfine)
#   --help, -h     Show this help message
#
# Environment Variables:
#   SOV_CLI_SKIP_RUST    Skip Rust installation (assume already installed)
#   SOV_CLI_SKIP_TESTS   Skip running tests

set -euo pipefail

# Color output
readonly RED='\033[0;31m'
readonly GREEN='\033[0;32m'
readonly YELLOW='\033[1;33m'
readonly BLUE='\033[0;34m'
readonly BOLD='\033[1m'
readonly NC='\033[0m' # No Color

# Script configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
VERSION="2.1.0"

# Setup options
SKIP_TESTS=false
MINIMAL=false
SKIP_SYSTEM_DEPS=false

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --help|-h)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Setup development environment for sov-cli."
            echo ""
            echo "Options:"
            echo "  --skip-tests    Skip running tests after setup"
            echo "  --minimal       Install only essential tools (no tarpaulin, hyperfine)"
            echo "  --help, -h      Show this help message"
            echo ""
            echo "Environment Variables:"
            echo "  SOV_CLI_SKIP_RUST    Skip Rust installation"
            echo "  SOV_CLI_SKIP_TESTS   Skip running tests"
            echo ""
            echo "This script will:"
            echo "  1. Check and install Rust toolchain (rustup)"
            echo "  2. Install required components (rustfmt, clippy)"
            echo "  3. Install optional system dependencies (libxdo-dev)"
            echo "  4. Install cargo tools: cargo-watch, cargo-tarpaulin, hyperfine"
            echo "  5. Build the project in debug mode"
            echo "  6. Run tests to verify setup"
            exit 0
            ;;
        --skip-tests)
            SKIP_TESTS=true
            shift
            ;;
        --minimal)
            MINIMAL=true
            shift
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            echo "Use --help for usage information"
            exit 1
            ;;
    esac
done

# Environment variable overrides
[[ "${SOV_CLI_SKIP_TESTS:-}" == "1" ]] && SKIP_TESTS=true

# Print header
echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║         sov-cli v${VERSION} Development Setup               ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo ""

# Counter for installed tools
TOOLS_INSTALLED=0
TOOLS_SKIPPED=0

# Helper functions
error_exit() {
    echo -e "${RED}ERROR: $1${NC}" >&2
    exit 1
}

success_msg() {
    echo -e "${GREEN}✓ $1${NC}"
    ((TOOLS_INSTALLED++)) || true
}

warning_msg() {
    echo -e "${YELLOW}⚠ $1${NC}"
}

info_msg() {
    echo -e "${BLUE}ℹ $1${NC}"
}

skip_msg() {
    echo -e "${YELLOW}⊘ $1${NC}"
    ((TOOLS_SKIPPED++)) || true
}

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

# Step 1: Verify OS compatibility
echo -e "${BOLD}Step 1: Detecting Operating System${NC}"
if [[ "$OS" == "unknown" ]]; then
    error_exit "Unsupported operating system: $OSTYPE"
fi
success_msg "Detected OS: $OS"
echo ""

# Step 2: Check and install Rust toolchain
echo -e "${BOLD}Step 2: Rust Toolchain${NC}"

if [[ "${SOV_CLI_SKIP_RUST:-}" == "1" ]]; then
    skip_msg "Skipping Rust installation (SOV_CLI_SKIP_RUST=1)"
elif command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version)
    success_msg "Rust already installed: $RUST_VERSION"

    # Check for rustup updates
    if command -v rustup &> /dev/null; then
        info_msg "Checking for rustup updates..."
        rustup update &> /dev/null || true
        success_msg "Rust toolchain up to date"
    fi
else
    info_msg "Rust not found. Installing rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"

    if ! command -v rustc &> /dev/null; then
        error_exit "Rust installation failed. Please install manually."
    fi
    success_msg "Rust installed via rustup"
fi

# Verify cargo
if ! command -v cargo &> /dev/null; then
    error_exit "cargo not found. Please ensure Rust is properly installed."
fi
CARGO_VERSION=$(cargo --version)
success_msg "Cargo: $CARGO_VERSION"
echo ""

# Step 3: Install required Rust components
echo -e "${BOLD}Step 3: Required Rust Components${NC}"

# Install rustfmt
if command -v rustfmt &> /dev/null; then
    RUSTFMT_VERSION=$(rustfmt --version)
    success_msg "rustfmt already installed: $RUSTFMT_VERSION"
else
    info_msg "Installing rustfmt..."
    rustup component add rustfmt || error_exit "Failed to install rustfmt"
    success_msg "rustfmt installed"
fi

# Install clippy
if command -v cargo-clippy &> /dev/null; then
    CLIPPY_VERSION=$(cargo clippy --version)
    success_msg "clippy already installed: $CLIPPY_VERSION"
else
    info_msg "Installing clippy..."
    rustup component add clippy || error_exit "Failed to install clippy"
    success_msg "clippy installed"
fi

# Install rust-analyzer (useful for IDEs)
if ! command -v rust-analyzer &> /dev/null; then
    info_msg "Installing rust-analyzer (for IDE support)..."
    rustup component add rust-analyzer 2>/dev/null || true
    if command -v rust-analyzer &> /dev/null; then
        success_msg "rust-analyzer installed"
    else
        warning_msg "rust-analyzer not available for this toolchain"
    fi
else
    success_msg "rust-analyzer already installed"
fi
echo ""

# Step 4: Install optional system dependencies
echo -e "${BOLD}Step 4: System Dependencies${NC}"

# libxdo-dev for desktop features (Linux only)
if [[ "$OS" == "linux" ]] || [[ "$OS" == "wsl" ]]; then
    if [[ ! -f "/usr/include/xdo.h" ]] 2>/dev/null; then
        info_msg "Installing libxdo-dev for desktop automation features..."

        if command -v apt-get &> /dev/null; then
            sudo apt-get update -qq
            sudo apt-get install -y libxdo-dev >/dev/null 2>&1 && \
                success_msg "libxdo-dev installed (apt-get)" || \
                warning_msg "Failed to install libxdo-dev. Desktop features may not work."
        elif command -v dnf &> /dev/null; then
            sudo dnf install -y libX11-devel libxdo-devel >/dev/null 2>&1 && \
                success_msg "libxdo-devel installed (dnf)" || \
                warning_msg "Failed to install libxdo-devel. Desktop features may not work."
        elif command -v pacman &> /dev/null; then
            sudo pacman -S --noconfirm libxd Basedevel >/dev/null 2>&1 && \
                success_msg "libxdo installed (pacman)" || \
                warning_msg "Failed to install libxdo. Desktop features may not work."
        else
            warning_msg "Could not detect package manager. Please install libxdo-dev manually."
        fi
    else
        success_msg "libxdo-dev already installed"
    fi
elif [[ "$OS" == "macos" ]]; then
    if command -v brew &> /dev/null; then
        if ! brew list xdotool &> /dev/null; then
            info_msg "Installing xdotool via Homebrew..."
            brew install xdotool >/dev/null 2>&1 && \
                success_msg "xdotool installed" || \
                warning_msg "Failed to install xdotool. Desktop features may not work."
        else
            success_msg "xdotool already installed"
        fi
    else
        warning_msg "Homebrew not found. Desktop features may not work."
    fi
fi
echo ""

# Step 5: Install cargo development tools
echo -e "${BOLD}Step 5: Cargo Development Tools${NC}"

# cargo-watch for auto-reload during development
if command -v cargo-watch &> /dev/null; then
    CARGO_WATCH_VERSION=$(cargo watch --version 2>/dev/null || echo "unknown")
    success_msg "cargo-watch already installed: $CARGO_WATCH_VERSION"
else
    info_msg "Installing cargo-watch (for auto-reload during development)..."
    cargo install cargo-watch >/dev/null 2>&1 && \
        success_msg "cargo-watch installed" || \
        warning_msg "Failed to install cargo-watch. Manual install: cargo install cargo-watch"
fi

if [[ "$MINIMAL" == false ]]; then
    # cargo-tarpaulin for coverage
    if command -v cargo-tarpaulin &> /dev/null; then
        TARPULIN_VERSION=$(cargo tarpaulin --version 2>/dev/null | head -1 || echo "unknown")
        success_msg "cargo-tarpaulin already installed: $TARPULIN_VERSION"
    else
        info_msg "Installing cargo-tarpaulin (for code coverage)..."
        cargo install cargo-tarpaulin >/dev/null 2>&1 && \
            success_msg "cargo-tarpaulin installed" || \
            warning_msg "Failed to install cargo-tarpaulin. Manual install: cargo install cargo-tarpaulin"
    fi

    # hyperfine for benchmarking
    if command -v hyperfine &> /dev/null; then
        HYPERFINE_VERSION=$(hyperfine --version 2>/dev/null | head -1 || echo "unknown")
        success_msg "hyperfine already installed: $HYPERFINE_VERSION"
    else
        info_msg "Installing hyperfine (for benchmarking)..."
        cargo install hyperfine >/dev/null 2>&1 && \
            success_msg "hyperfine installed" || \
            warning_msg "Failed to install hyperfine. Manual install: cargo install hyperfine"
    fi
fi
echo ""

# Step 6: Build the project
echo -e "${BOLD}Step 6: Building Project${NC}"
cd "$PROJECT_ROOT"

info_msg "Building sov-cli in debug mode..."
if cargo build 2>&1; then
    BINARY_PATH="$PROJECT_ROOT/target/debug/sov-cli"
    if [[ -f "$BINARY_PATH" ]]; then
        BINARY_SIZE=$(du -h "$BINARY_PATH" | cut -f1)
        success_msg "Project built successfully: $BINARY_PATH ($BINARY_SIZE)"
    else
        error_exit "Build succeeded but binary not found"
    fi
else
    error_exit "Build failed. Please check the error messages above."
fi
echo ""

# Step 7: Run tests to verify setup
if [[ "$SKIP_TESTS" == false ]]; then
    echo -e "${BOLD}Step 7: Running Tests${NC}"
    info_msg "Running test suite to verify setup..."

    if cargo test --quiet 2>&1; then
        TEST_COUNT=$(cargo test --quiet 2>&1 | grep -o "test result: ok" | wc -l)
        success_msg "All tests passed!"
    else
        error_exit "Tests failed. Please check the error messages above."
    fi
else
    echo -e "${BOLD}Step 7: Running Tests${NC}"
    skip_msg "Skipping tests (--skip-tests flag)"
fi
echo ""

# Final summary
echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║              Development Setup Complete!                   ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo ""
echo -e "${GREEN}✓ Development environment is ready!${NC}"
echo ""
echo "Summary:"
echo "  Tools installed: $TOOLS_INSTALLED"
echo "  Tools skipped:   $TOOLS_SKIPPED"
echo ""
echo "Installed Tools:"
echo "  - rustc $(rustc --version)"
echo "  - cargo $(cargo --version)"
echo "  - rustfmt $(rustfmt --version)"
echo "  - clippy $(cargo clippy --version)"
if command -v cargo-watch &> /dev/null; then
    echo "  - cargo-watch $(cargo watch --version 2>/dev/null || echo "installed")"
fi
if command -v cargo-tarpaulin &> /dev/null && [[ "$MINIMAL" == false ]]; then
    echo "  - cargo-tarpaulin $(cargo tarpaulin --version 2>/dev/null | head -1 || echo "installed")"
fi
if command -v hyperfine &> /dev/null && [[ "$MINIMAL" == false ]]; then
    echo "  - hyperfine $(hyperfine --version 2>/dev/null | head -1 || echo "installed")"
fi
echo ""
echo "Quick Start Commands:"
echo "  cargo watch -x check         # Auto-rebuild on changes"
echo "  cargo watch -x 'test --quiet' # Auto-run tests on changes"
echo "  cargo clippy                 # Run linter"
echo "  cargo fmt                    # Format code"
echo "  cargo test                   # Run tests"
echo "  cargo build --release        # Build release binary"
echo ""
echo "Project Location:"
echo "  $PROJECT_ROOT"
echo ""
echo "Configuration:"
echo "  Config file: \$HOME/.config/sov-cli/sovereign.toml"
echo "  Run: sov-cli config to configure"
echo ""
echo "For more information, see docs/CONTRIBUTING_GUIDE.md"
echo ""
