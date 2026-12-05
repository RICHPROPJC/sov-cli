#!/usr/bin/env bash
# coverage_report.sh — Generate detailed code coverage report for sov-cli
#
# This script uses cargo-tarpaulin to generate code coverage reports with
# HTML output. Tarpaulin is a Rust code coverage tool similar to coveralls.
#
# Requirements:
#   - cargo-tarpaulin: `cargo install cargo-tarpaulin`
#   - Linux (tarpaulin works best on Linux; macOS/WSL limited)
#
# Usage:
#   ./scripts/coverage_report.sh [--no-browser]
#
# Options:
#   --no-browser    Skip opening the HTML report automatically

set -euo pipefail

# Colors for output
readonly RED='\033[0;31m'
readonly GREEN='\033[0;32m'
readonly YELLOW='\033[1;33m'
readonly NC='\033[0m' # No Color

# Default values
OPEN_BROWSER=true
OUTPUT_DIR="coverage"
SOURCE_DIR="."

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --no-browser)
            OPEN_BROWSER=false
            shift
            ;;
        -h|--help)
            echo "Usage: $0 [--no-browser]"
            echo ""
            echo "Generate code coverage report using cargo-tarpaulin."
            echo ""
            echo "Options:"
            echo "  --no-browser    Skip opening the HTML report automatically"
            echo "  -h, --help      Show this help message"
            exit 0
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            exit 1
            ;;
    esac
done

# Check if tarpaulin is installed
if ! command -v cargo-tarpaulin &> /dev/null; then
    echo -e "${YELLOW}cargo-tarpaulin is not installed.${NC}"
    echo ""
    echo "To install, run:"
    echo "  cargo install cargo-tarpaulin"
    echo ""
    echo "Note: Tarpaulin works best on Linux. On macOS/WSL, some features may be limited."
    exit 1
fi

echo -e "${GREEN}=== sov-cli Code Coverage Report ===${NC}"
echo ""

# Create output directory
mkdir -p "$OUTPUT_DIR"

# Run tarpaulin with HTML output
echo "Running cargo tarpaulin..."
echo "Output directory: $OUTPUT_DIR"
echo ""

cargo tarpaulin \
    --all-features \
    --output-dir "$OUTPUT_DIR" \
    --output-html \
    --output Xml \
    --timeout 300 \
    --fail-under 0 \
    --verbose

# Check if HTML report was generated
HTML_REPORT="$OUTPUT_DIR/index.html"

if [[ -f "$HTML_REPORT" ]]; then
    echo ""
    echo -e "${GREEN}✓ Coverage report generated successfully!${NC}"
    echo ""
    echo "HTML report: $HTML_REPORT"

    # Try to open browser
    if [[ "$OPEN_BROWSER" == true ]]; then
        echo ""
        echo "Opening coverage report in browser..."

        if command -v xdg-open &> /dev/null; then
            xdg-open "$HTML_REPORT" 2>/dev/null || true
        elif command -v open &> /dev/null; then
            open "$HTML_REPORT" 2>/dev/null || true
        else
            echo -e "${YELLOW}Could not detect browser command. Please open manually:${NC}"
            echo "  file://$(pwd)/$HTML_REPORT"
        fi
    else
        echo ""
        echo "To view the report, open:"
        echo "  file://$(pwd)/$HTML_REPORT"
    fi
else
    echo -e "${RED}✗ Failed to generate HTML report${NC}"
    echo "Check the output above for errors."
    exit 1
fi

# Print summary
echo ""
echo "Coverage artifacts:"
ls -lh "$OUTPUT_DIR" 2>/dev/null || true

echo ""
echo -e "${GREEN}Done!${NC}"
