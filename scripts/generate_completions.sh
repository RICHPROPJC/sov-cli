#!/usr/bin/env bash
# generate_completions.sh — Shell Completion Generation Script for sov-cli
#
# This script generates shell completion files for sov-cli using clap's
# completion generation feature. Supports bash, zsh, fish, elvish, and
# PowerShell completions.
#
# Requirements:
# - sov-cli binary (built via cargo build --release or development build)
#
# Usage:
#   ./scripts/generate_completions.sh                # Generate all completions
#   ./scripts/generate_completions.sh --help         # Show help
#   ./scripts/generate_completions.sh --bash         # Generate only bash
#   ./scripts/generate_completions.sh --output-dir . # Custom output location
#
# Supported Shells:
#   - bash    (Bash shell)
#   - zsh     (Z shell)
#   - fish    (Friendly Interactive Shell)
#   - elvish  (Elvish shell)
#   - powershell (PowerShell)

set -e

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Default settings
OUTPUT_DIR="completions"
GENERATE_ALL=true
SPECIFIED_SHELL=""

# Binary path (try release first, then debug)
BINARY="./target/release/sov-cli"
if [ ! -f "$BINARY" ]; then
    BINARY="./target/debug/sov-cli"
fi

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --help|-h)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Generate shell completion scripts for sov-cli."
            echo ""
            echo "Options:"
            echo "  --help, -h              Show this help message"
            echo "  --bash                  Generate bash completion only"
            echo "  --zsh                   Generate zsh completion only"
            echo "  --fish                  Generate fish completion only"
            echo "  --elvish                Generate elvish completion only"
            echo "  --powershell            Generate PowerShell completion only"
            echo "  --output-dir DIR        Set output directory (default: completions/)"
            echo ""
            echo "Examples:"
            echo "  $0                      # Generate all completions"
            echo "  $0 --bash               # Generate bash only"
            echo "  $0 --output-dir /usr/share/bash-completion/completions"
            echo ""
            echo "Installation Instructions:"
            echo "  Bash:"
            echo "    cp completions/sov-cli.bash ~/.local/share/bash-completion/completions/sov-cli"
            echo "    or"
            echo "    sudo cp completions/sov-cli.bash /usr/share/bash-completion/completions/sov-cli"
            echo ""
            echo "  Zsh:"
            echo "    cp completions/sov-cli.zsh ~/.zfunc/_sov-cli"
            echo "    # Add to ~/.zshrc: fpath=(~/.zfunc \$fpath)"
            echo "    # Then run: compinit"
            echo ""
            echo "  Fish:"
            echo "    cp completions/sov-cli.fish ~/.config/fish/completions/sov-cli.fish"
            echo ""
            echo "  Elvish:"
            echo "    mkdir -p ~/.config/elvish/lib"
            echo "    cp completions/sov-cli.elvish ~/.config/elvish/lib/"
            echo ""
            echo "  PowerShell:"
            echo "    mkdir -p ~\Documents\PowerShell\Completions"
            echo "    cp completions/sov-cli.ps1 ~\Documents\PowerShell\Completions\"
            echo "    # Add to profile: Import-Module ~\Documents\PowerShell\Completions\sov-cli.ps1"
            exit 0
            ;;
        --bash)
            GENERATE_ALL=false
            SPECIFIED_SHELL="bash"
            shift
            ;;
        --zsh)
            GENERATE_ALL=false
            SPECIFIED_SHELL="zsh"
            shift
            ;;
        --fish)
            GENERATE_ALL=false
            SPECIFIED_SHELL="fish"
            shift
            ;;
        --elvish)
            GENERATE_ALL=false
            SPECIFIED_SHELL="elvish"
            shift
            ;;
        --powershell)
            GENERATE_ALL=false
            SPECIFIED_SHELL="powershell"
            shift
            ;;
        --output-dir)
            OUTPUT_DIR="$2"
            shift 2
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            echo "Use --help for usage information"
            exit 1
            ;;
    esac
done

# Check if binary exists
if [ ! -f "$BINARY" ]; then
    echo -e "${RED}ERROR: sov-cli binary not found${NC}"
    echo "Tried: ./target/release/sov-cli and ./target/debug/sov-cli"
    echo ""
    echo "Please build sov-cli first:"
    echo "  cargo build --release    # For release build (recommended)"
    echo "  cargo build              # For development build"
    exit 1
fi

# Create output directory
mkdir -p "$OUTPUT_DIR"

# Print header
echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║        sov-cli Shell Completion Generator                 ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo ""
echo -e "${CYAN}Configuration:${NC}"
echo "  Binary: $BINARY"
echo "  Output: $OUTPUT_DIR/"
echo ""

# Function to generate completion for a specific shell
generate_completion() {
    local shell_name="$1"
    local shell_arg="$2"
    local output_file="$3"

    echo -e "${YELLOW}Generating ${shell_name} completion...${NC}"

    # Generate completion using sov-cli completion command
    if $BINARY completion "$shell_arg" > "$output_file" 2>/dev/null; then
        chmod +x "$output_file"
        local size=$(wc -c < "$output_file")
        echo -e "${GREEN}✓ ${shell_name}: ${output_file} (${size} bytes)${NC}"
        return 0
    else
        echo -e "${RED}✗ ${shell_name}: Failed to generate${NC}"
        return 1
    fi
}

# Track success
GENERATED=0
FAILED=0

# Generate completions
if [ "$GENERATE_ALL" = true ]; then
    echo -e "${CYAN}Generating completions for all shells...${NC}"
    echo ""

    # Bash
    if generate_completion "bash" "bash" "${OUTPUT_DIR}/sov-cli.bash"; then
        GENERATED=$((GENERATED + 1))
    else
        FAILED=$((FAILED + 1))
    fi

    # Zsh
    if generate_completion "zsh" "zsh" "${OUTPUT_DIR}/sov-cli.zsh"; then
        GENERATED=$((GENERATED + 1))
    else
        FAILED=$((FAILED + 1))
    fi

    # Fish
    if generate_completion "fish" "fish" "${OUTPUT_DIR}/sov-cli.fish"; then
        GENERATED=$((GENERATED + 1))
    else
        FAILED=$((FAILED + 1))
    fi

    # Elvish
    if generate_completion "elvish" "elvish" "${OUTPUT_DIR}/sov-cli.elvish"; then
        GENERATED=$((GENERATED + 1))
    else
        FAILED=$((FAILED + 1))
    fi

    # PowerShell
    if generate_completion "PowerShell" "powershell" "${OUTPUT_DIR}/sov-cli.ps1"; then
        GENERATED=$((GENERATED + 1))
    else
        FAILED=$((FAILED + 1))
    fi
else
    echo -e "${CYAN}Generating completion for: ${SPECIFIED_SHELL}${NC}"
    echo ""

    case "$SPECIFIED_SHELL" in
        bash)
            if generate_completion "bash" "bash" "${OUTPUT_DIR}/sov-cli.bash"; then
                GENERATED=$((GENERATED + 1))
            else
                FAILED=$((FAILED + 1))
            fi
            ;;
        zsh)
            if generate_completion "zsh" "zsh" "${OUTPUT_DIR}/sov-cli.zsh"; then
                GENERATED=$((GENERATED + 1))
            else
                FAILED=$((FAILED + 1))
            fi
            ;;
        fish)
            if generate_completion "fish" "fish" "${OUTPUT_DIR}/sov-cli.fish"; then
                GENERATED=$((GENERATED + 1))
            else
                FAILED=$((FAILED + 1))
            fi
            ;;
        elvish)
            if generate_completion "elvish" "elvish" "${OUTPUT_DIR}/sov-cli.elvish"; then
                GENERATED=$((GENERATED + 1))
            else
                FAILED=$((FAILED + 1))
            fi
            ;;
        powershell)
            if generate_completion "PowerShell" "powershell" "${OUTPUT_DIR}/sov-cli.ps1"; then
                GENERATED=$((GENERATED + 1))
            else
                FAILED=$((FAILED + 1))
            fi
            ;;
    esac
fi

# Summary
echo ""
echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║                    Summary                                ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo ""
echo -e "${GREEN}Generated: ${GENERATED} completion(s)${NC}"

if [ $FAILED -gt 0 ]; then
    echo -e "${RED}Failed: ${FAILED} completion(s)${NC}"
    exit 1
fi

echo ""
echo -e "${CYAN}Output directory: ${OUTPUT_DIR}/${NC}"
echo ""
echo "To install completions, use:"
echo "  $0 --help"
echo ""

exit 0
