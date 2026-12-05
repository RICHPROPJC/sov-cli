#!/usr/bin/env bash
# bench.sh — Performance Benchmarking Script for sov-cli
#
# This script benchmarks various sov-cli operations to measure performance.
# Uses hyperfine if available, falls back to basic time command.
# Outputs results in both JSON and human-readable formats.
#
# Requirements:
# - sov-cli binary (built via cargo build --release)
# - hyperfine (optional, for advanced benchmarking)
#
# Usage:
#   ./scripts/bench.sh                    # Run all benchmarks
#   ./scripts/bench.sh --help             # Show help
#   ./scripts/bench.sh --json             # Output JSON only
#   ./scripts/bench.sh --warmup 5         # Set warmup runs (default: 3)
#
# Benchmarked Operations:
#   - sov-cli --help        CLI startup time
#   - sov-cli doctor        Health check speed
#   - sov-cli version       Version output speed
#   - sov-cli tools list    Tool enumeration time

set -e

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Default settings
WARMUP_RUNS=3
JSON_ONLY=false
OUTPUT_DIR="benchmark_results"
TIMESTAMP=$(date +"%Y%m%d_%H%M%S")
JSON_FILE="${OUTPUT_DIR}/bench_${TIMESTAMP}.json"

# Binary path
BINARY="./target/release/sov-cli"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --help|-h)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --help, -h          Show this help message"
            echo "  --json              Output JSON only (no human-readable output)"
            echo "  --warmup N          Set number of warmup runs (default: 3)"
            echo "  --output-dir DIR    Set output directory (default: benchmark_results)"
            echo ""
            echo "Example:"
            echo "  $0                  # Run all benchmarks"
            echo "  $0 --json           # JSON output only"
            echo "  $0 --warmup 5       # 5 warmup runs"
            exit 0
            ;;
        --json)
            JSON_ONLY=true
            shift
            ;;
        --warmup)
            WARMUP_RUNS="$2"
            shift 2
            ;;
        --output-dir)
            OUTPUT_DIR="$2"
            JSON_FILE="${OUTPUT_DIR}/bench_${TIMESTAMP}.json"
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
    echo -e "${RED}ERROR: Binary not found at $BINARY${NC}"
    echo "Please build sov-cli first: cargo build --release"
    exit 1
fi

# Create output directory
mkdir -p "$OUTPUT_DIR"

# Print header
if [ "$JSON_ONLY" = false ]; then
    echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${BLUE}║         sov-cli Performance Benchmark Suite               ║${NC}"
    echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
    echo ""
    echo -e "${YELLOW}Configuration:${NC}"
    echo "  Binary: $BINARY"
    echo "  Warmup runs: $WARMUP_RUNS"
    echo "  Output: $JSON_FILE"
    echo ""
fi

# Initialize JSON output
cat > "$JSON_FILE" << EOF
{
  "timestamp": "$(date -Iseconds)",
  "binary": "$BINARY",
  "warmup_runs": $WARMUP_RUNS,
  "benchmarks": []
}
EOF

# Check for hyperfine
if command -v hyperfine &> /dev/null; then
    USE_HYPERFINE=true
    if [ "$JSON_ONLY" = false ]; then
        echo -e "${GREEN}✓ Found hyperfine — using advanced benchmarking${NC}"
        echo ""
    fi
else
    USE_HYPERFINE=false
    if [ "$JSON_ONLY" = false ]; then
        echo -e "${YELLOW}⚠ hyperfine not found — using basic time command${NC}"
        echo "  Install hyperfine for better benchmarks: cargo install hyperfine"
        echo ""
    fi
fi

# Benchmark function
run_benchmark() {
    local name="$1"
    local command="$2"
    local description="$3"

    if [ "$JSON_ONLY" = false ]; then
        echo -e "${BLUE}▶ Benchmark: ${name}${NC}"
        echo "  $description"
    fi

    if [ "$USE_HYPERFINE" = true ]; then
        # Run with hyperfine
        local result=$(hyperfine --warmup "$WARMUP_RUNS" --show-output --output=pipe "$command" 2>&1)
        local mean_time=$(echo "$result" | grep "Time (mean)" | awk '{print $4, $5}')
        local stddev=$(echo "$result" | grep "std. dev." | awk '{print $4, $5}')

        if [ "$JSON_ONLY" = false ]; then
            echo -e "  ${GREEN}Mean: $mean_time${NC}"
            echo -e "  ${YELLOW}Std Dev: $stddev${NC}"
            echo ""
        fi

        # Parse mean time in seconds (remove 's' suffix and convert to ms)
        local time_ms=$(echo "$result" | grep "Time (mean)" | awk '{print $4}' | sed 's/s$//' | awk '{printf "%.2f", $1 * 1000}')

        # Add to JSON
        tmp=$(mktemp)
        jq --arg name "$name" \
           --arg desc "$description" \
           --arg mean "$mean_time" \
           --arg stddev "$stddev" \
           --arg time_ms "$time_ms" \
           '.benchmarks += [{
               "name": $name,
               "description": $desc,
               "mean": $mean,
               "stddev": $stddev,
               "mean_ms": ($time_ms | tonumber)
           }]' "$JSON_FILE" > "$tmp"
        mv "$tmp" "$JSON_FILE"

    else
        # Run with basic time command
        local total_time=0
        local runs=5

        for i in $(seq 1 $runs); do
            local output=$(/usr/bin/time -f "%e" $command 2>&1 >/dev/null)
            total_time=$(echo "$total_time + $output" | bc)
        done

        local mean_s=$(echo "scale=4; $total_time / $runs" | bc)
        local mean_ms=$(echo "$mean_s * 1000" | bc)
        local mean_ms_formatted=$(printf "%.2f" "$mean_ms")
        local mean_s_formatted=$(printf "%.4f" "$mean_s")

        if [ "$JSON_ONLY" = false ]; then
            echo -e "  ${GREEN}Mean: ${mean_ms_formatted} ms${NC}"
            echo ""
        fi

        # Add to JSON
        tmp=$(mktemp)
        jq --arg name "$name" \
           --arg desc "$description" \
           --arg mean "${mean_s_formatted}s" \
           --arg mean_ms "$mean_ms_formatted" \
           '.benchmarks += [{
               "name": $name,
               "description": $desc,
               "mean": $mean,
               "mean_ms": ($mean_ms | tonumber),
               "stddev": "N/A (hyperfine required)"
           }]' "$JSON_FILE" > "$tmp"
        mv "$tmp" "$JSON_FILE"
    fi
}

# Run benchmarks
run_benchmark \
    "CLI Startup" \
    "$BINARY --help" \
    "Time to display help text (measures CLI initialization)"

run_benchmark \
    "Health Check" \
    "$BINARY doctor" \
    "Time to run system health check"

run_benchmark \
    "Version Output" \
    "$BINARY version" \
    "Time to display version information"

run_benchmark \
    "Tool Enumeration" \
    "$BINARY tools list" \
    "Time to list all available tools"

# Summary
if [ "$JSON_ONLY" = false ]; then
    echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${BLUE}║                    Benchmark Summary                       ║${NC}"
    echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
    echo ""
    echo -e "${GREEN}✓ All benchmarks completed${NC}"
    echo "  Results saved to: $JSON_FILE"
    echo ""
    echo "To view JSON results:"
    echo "  cat $JSON_FILE | jq '.'"
    echo ""
fi

# Print JSON if requested
if [ "$JSON_ONLY" = true ]; then
    cat "$JSON_FILE" | jq '.'
fi
