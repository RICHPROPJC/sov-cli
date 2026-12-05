#!/bin/bash
# Smoke test script for sov-cli release binary
# Tests all subcommands against the built release binary

set -e

BINARY="./target/release/sov-cli"
TOTAL_TESTS=0
PASSED_TESTS=0
FAILED_TESTS=0

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

run_test() {
    local test_name="$1"
    local test_cmd="$2"
    local expected_exit="${3:-0}"
    local check_output="${4:-}"

    TOTAL_TESTS=$((TOTAL_TESTS + 1))
    echo -n "[$TOTAL_TESTS] Testing: $test_name ... "

    if eval "$test_cmd" > /tmp/smoke_test_output.txt 2>&1; then
        actual_exit=$?
    else
        actual_exit=$?
    fi

    if [ "$actual_exit" -eq "$expected_exit" ]; then
        if [ -n "$check_output" ]; then
            if grep -q "$check_output" /tmp/smoke_test_output.txt 2>/dev/null; then
                echo -e "${GREEN}PASS${NC}"
                PASSED_TESTS=$((PASSED_TESTS + 1))
            else
                echo -e "${RED}FAIL${NC} (output check failed)"
                echo "  Expected output to contain: $check_output"
                echo "  Actual output:"
                cat /tmp/smoke_test_output.txt | sed 's/^/    /'
                FAILED_TESTS=$((FAILED_TESTS + 1))
            fi
        else
            echo -e "${GREEN}PASS${NC}"
            PASSED_TESTS=$((PASSED_TESTS + 1))
        fi
    else
        echo -e "${RED}FAIL${NC} (exit code $actual_exit, expected $expected_exit)"
        echo "  Command: $test_cmd"
        echo "  Output:"
        cat /tmp/smoke_test_output.txt | sed 's/^/    /'
        FAILED_TESTS=$((FAILED_TESTS + 1))
    fi
}

echo "======================================"
echo "sov-cli Smoke Test Suite"
echo "Binary: $BINARY"
echo "======================================"
echo

# Verify binary exists
if [ ! -f "$BINARY" ]; then
    echo -e "${RED}ERROR: Binary not found at $BINARY${NC}"
    exit 1
fi

# Test 1: --help exits 0
run_test "sov-cli --help" "\"$BINARY\" --help" 0

# Test 2: version prints "2.1.0"
run_test "sov-cli version prints 2.1.0" "\"$BINARY\" version" 0 "2.1.0"

# Test 3: config runs (displays current configuration)
run_test "sov-cli config" "\"$BINARY\" config" 0

# Test 4: config validate runs (using config-validate subcommand)
run_test "sov-cli config-validate" "\"$BINARY\" config-validate" 0

# Test 5: doctor runs
run_test "sov-cli doctor" "\"$BINARY\" doctor" 0

# Test 6: tools shows tool names
run_test "sov-cli tools" "\"$BINARY\" tools" 0

# Test 7: --help for each subcommand exits 0
echo ""
echo "Testing subcommand --help outputs:"
SUBCOMMANDS=("search" "read" "compute" "vision" "act" "github" "hf" "snapshot" "config" "completion" "tools" "version" "doctor" "config-validate")
for subcmd in "${SUBCOMMANDS[@]}"; do
    run_test "sov-cli $subcmd --help" "\"$BINARY\" $subcmd --help" 0
done

# Summary
echo ""
echo "======================================"
echo "Test Summary:"
echo "  Total:  $TOTAL_TESTS"
echo "  Passed: ${GREEN}$PASSED_TESTS${NC}"
if [ "$FAILED_TESTS" -gt 0 ]; then
    echo "  Failed: ${RED}$FAILED_TESTS${NC}"
    echo "======================================"
    exit 1
else
    echo "  Failed: $FAILED_TESTS"
    echo "======================================"
    echo -e "${GREEN}ALL TESTS PASSED${NC}"
    exit 0
fi
