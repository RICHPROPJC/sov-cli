#!/usr/bin/env bash
# lint.sh — Comprehensive Linting Script for sov-cli
#
# This script performs comprehensive linting on the sov-cli codebase:
# - Rust formatting check (cargo fmt)
# - Clippy linting (cargo clippy)
# - Compilation check (cargo check)
# - Trailing whitespace detection
# - Line length validation (100 char max)
# - TODO/FIXME comment scanning
#
# Requirements:
# - Rust toolchain (rustfmt, clippy, cargo)
# - grep, find, jq (optional, for JSON output)
#
# Usage:
#   ./scripts/lint.sh                    # Run all lint checks
#   ./scripts/lint.sh --json             # Output results as JSON
#   ./scripts/lint.sh --fix              # Auto-fix issues where possible
#   ./scripts/lint.sh --help             # Show help
#
# Exit Codes:
#   0 - All checks passed
#   1 - One or more checks failed
#   2 - Usage error

set -e

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Default settings
FIX=false
JSON_ONLY=false
OUTPUT_FILE=""
FAIL_FAST=false
MAX_LINE_LENGTH=100

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --help|-h)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --help, -h          Show this help message"
            echo "  --json              Output results as JSON"
            echo "  --fix               Auto-fix issues (cargo fmt -- --write-mode=overlap)"
            echo "  --output FILE       Write results to file"
            echo "  --fail-fast         Exit on first failure"
            echo "  --max-length N      Maximum line length (default: 100)"
            echo ""
            echo "Exit Codes:"
            echo "  0 - All checks passed"
            echo "  1 - One or more checks failed"
            echo "  2 - Usage error"
            exit 0
            ;;
        --json)
            JSON_ONLY=true
            shift
            ;;
        --fix)
            FIX=true
            shift
            ;;
        --output)
            OUTPUT_FILE="$2"
            shift 2
            ;;
        --fail-fast)
            FAIL_FAST=true
            shift
            ;;
        --max-length)
            MAX_LINE_LENGTH="$2"
            shift 2
            ;;
        *)
            echo -e "${RED}ERROR: Unknown option: $1${NC}" >&2
            echo "Use --help for usage information" >&2
            exit 2
            ;;
    esac
done

# Initialize results
FAILED_CHECKS=()
TOTAL_CHECKS=0
PASSED_CHECKS=0

# Function to run a check and track results
run_check() {
    local name="$1"
    local command="$2"

    TOTAL_CHECKS=$((TOTAL_CHECKS + 1))

    if [ "$JSON_ONLY" = false ]; then
        echo -e "${BLUE}▶ $name${NC}"
    fi

    if eval "$command" > /tmp/lint_output_$$.txt 2>&1; then
        PASSED_CHECKS=$((PASSED_CHECKS + 1))
        if [ "$JSON_ONLY" = false ]; then
            echo -e "  ${GREEN}✓ PASSED${NC}"
            echo ""
        fi
        return 0
    else
        FAILED_CHECKS+=("$name")
        if [ "$JSON_ONLY" = false ]; then
            echo -e "  ${RED}✗ FAILED${NC}"
            echo -e "${CYAN}Output:${NC}"
            cat /tmp/lint_output_$$.txt | sed 's/^/    /'
            echo ""
        fi
        rm -f /tmp/lint_output_$$.txt
        if [ "$FAIL_FAST" = true ]; then
            exit 1
        fi
        return 1
    fi
}

# Print header
if [ "$JSON_ONLY" = false ]; then
    echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${BLUE}║              sov-cli Linting Suite                       ║${NC}"
    echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
    echo ""
    echo -e "${YELLOW}Configuration:${NC}"
    echo "  Max line length: $MAX_LINE_LENGTH"
    echo "  Auto-fix: $FIX"
    echo "  Fail fast: $FAIL_FAST"
    echo ""
fi

# Check 1: Rust formatting
FMT_CMD="cargo fmt --all -- --check"
if [ "$FIX" = true ]; then
    FMT_CMD="cargo fmt --all"
fi
run_check "Rust Formatting (cargo fmt)" "$FMT_CMD"

# Check 2: Clippy linting
CLIPPY_CMD="cargo clippy --all-targets --all-features -- -D warnings"
if [ "$FIX" = true ]; then
    # Clippy doesn't have auto-fix, but we can try
    CLIPPY_CMD="cargo clippy --all-targets --all-features --fix --allow-dirty -- -D warnings"
fi
run_check "Clippy Linting" "$CLIPPY_CMD"

# Check 3: Compilation check
run_check "Compilation Check (cargo check)" "cargo check --all-features"

# Check 4: Trailing whitespace
if [ "$JSON_ONLY" = false ]; then
    run_check "Trailing Whitespace" "grep -rI '[[:space:]]$' --include='*.rs' --include='*.md' --include='*.toml' --include='*.yaml' --include='*.yml' src/ docs/ examples/ tests/ || ! grep -q . /tmp/lint_output_$$.txt"
else
    # Silent check for JSON mode
    if grep -rI '[[:space:]]$' --include='*.rs' --include='*.md' --include='*.toml' --include='*.yaml' --include='*.yml' src/ docs/ examples/ tests/ > /tmp/lint_output_$$.txt 2>&1; then
        FAILED_CHECKS+=("Trailing Whitespace")
        TOTAL_CHECKS=$((TOTAL_CHECKS + 1))
        rm -f /tmp/lint_output_$$.txt
        if [ "$FAIL_FAST" = true ]; then
            exit 1
        fi
    else
        TOTAL_CHECKS=$((TOTAL_CHECKS + 1))
        PASSED_CHECKS=$((PASSED_CHECKS + 1))
        rm -f /tmp/lint_output_$$.txt
    fi
fi

# Check 5: Line length
check_line_length() {
    local found=0
    while IFS= read -r -d '' file; do
        while IFS= read -r line; do
            local line_num=$(echo "$line" | cut -d: -f1)
            local length=$(echo "$line" | cut -d: -f2)
            if [ "$length" -gt "$MAX_LINE_LENGTH" ]; then
                echo "  $file:$line_num (length: $length)"
                found=1
            fi
        done < <(awk "{print NR \": \" length(\$0)}\" "$file" | grep -E ":[0-9]+ ($((MAX_LINE_LENGTH + 1))|[0-9]+)$")
    done < <(find src/ tests/ examples/ -name '*.rs' -print0 2>/dev/null)
    return $found
}

if check_line_length > /tmp/lint_output_$$.txt 2>&1; then
    if [ "$JSON_ONLY" = false ]; then
        TOTAL_CHECKS=$((TOTAL_CHECKS + 1))
        PASSED_CHECKS=$((PASSED_CHECKS + 1))
        echo -e "${BLUE}▶ Line Length (max $MAX_LINE_LENGTH chars)${NC}"
        echo -e "  ${GREEN}✓ PASSED${NC}"
        echo ""
    fi
else
    TOTAL_CHECKS=$((TOTAL_CHECKS + 1))
    FAILED_CHECKS+=("Line Length")
    if [ "$JSON_ONLY" = false ]; then
        echo -e "${BLUE}▶ Line Length (max $MAX_LINE_LENGTH chars)${NC}"
        echo -e "  ${RED}✗ FAILED${NC}"
        echo -e "${CYAN}Files with long lines:${NC}"
        cat /tmp/lint_output_$$.txt
        echo ""
    fi
    rm -f /tmp/lint_output_$$.txt
    if [ "$FAIL_FAST" = true ]; then
        exit 1
    fi
fi

# Check 6: TODO/FIXME comments
check_todo_comments() {
    local found=0
    while IFS= read -r -d '' file; do
        if grep -Hn "\(TODO\|FIXME\)" "$file" > /tmp/todo_$$.txt 2>&1; then
            while IFS= read -r line; do
                echo "  $line"
                found=1
            done < /tmp/todo_$$.txt
        fi
    done < <(find src/ tests/ examples/ -name '*.rs' -print0 2>/dev/null)
    rm -f /tmp/todo_$$.txt
    return $found
}

# Note: Finding TODO/FIXME is informational, not a failure
if check_todo_comments > /tmp/lint_output_$$.txt 2>&1; then
    if [ "$JSON_ONLY" = false ]; then
        echo -e "${BLUE}▶ TODO/FIXME Comments${NC}"
        echo -e "  ${YELLOW}ℹ Found${NC} (informational, not a failure)"
        echo -e "${CYAN}Locations:${NC}"
        head -20 /tmp/lint_output_$$.txt
        if [ $(wc -l < /tmp/lint_output_$$.txt) -gt 20 ]; then
            echo "  ... and more"
        fi
        echo ""
    fi
    rm -f /tmp/lint_output_$$.txt
fi

# Generate output
if [ "$JSON_ONLY" = true ]; then
    # JSON output
    cat > /tmp/lint_json_$$.json << EOF
{
  "timestamp": "$(date -Iseconds)",
  "total_checks": $TOTAL_CHECKS,
  "passed_checks": $PASSED_CHECKS,
  "failed_checks": ${#FAILED_CHECKS[@]},
  "success": $([ ${#FAILED_CHECKS[@]} -eq 0 ] && echo true || echo false),
  "failed_check_names": [$(IFS=,; echo "${FAILED_CHECKS[*]}" | sed 's/.*/"&"/g' | tr '\n' ',' | sed 's/,$//')],
  "max_line_length": $MAX_LINE_LENGTH
}
EOF
    cat /tmp/lint_json_$$.json | jq '.'
    rm -f /tmp/lint_json_$$.json
else
    # Human-readable summary
    echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${BLUE}║                    Lint Summary                           ║${NC}"
    echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
    echo ""
    echo -e "Total Checks: $TOTAL_CHECKS"
    echo -e "${GREEN}Passed: $PASSED_CHECKS${NC}"
    echo -e "${RED}Failed: ${#FAILED_CHECKS[@]}${NC}"
    echo ""

    if [ ${#FAILED_CHECKS[@]} -gt 0 ]; then
        echo -e "${RED}Failed Checks:${NC}"
        for check in "${FAILED_CHECKS[@]}"; do
            echo -e "  ${RED}✗${NC} $check"
        done
        echo ""
        echo -e "${YELLOW}Tip: Run $0 --fix to auto-fix some issues${NC}"
    else
        echo -e "${GREEN}✓ All lint checks passed!${NC}"
    fi
    echo ""
fi

# Write to output file if specified
if [ -n "$OUTPUT_FILE" ]; then
    if [ "$JSON_ONLY" = true ]; then
        cp /tmp/lint_json_$$.json "$OUTPUT_FILE"
        rm -f /tmp/lint_json_$$.json
    else
        {
            echo "sov-cli Lint Report"
            echo "=================="
            echo "Generated: $(date)"
            echo ""
            echo "Total Checks: $TOTAL_CHECKS"
            echo "Passed: $PASSED_CHECKS"
            echo "Failed: ${#FAILED_CHECKS[@]}"
            echo ""
            if [ ${#FAILED_CHECKS[@]} -gt 0 ]; then
                echo "Failed Checks:"
                for check in "${FAILED_CHECKS[@]}"; do
                    echo "  - $check"
                done
            fi
        } > "$OUTPUT_FILE"
    fi
    echo "Report saved to: $OUTPUT_FILE"
fi

# Exit with appropriate code
if [ ${#FAILED_CHECKS[@]} -gt 0 ]; then
    exit 1
else
    exit 0
fi
