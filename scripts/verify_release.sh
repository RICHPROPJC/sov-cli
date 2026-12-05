#!/bin/bash
# Release verification automation script for sov-cli
# Downloads release artifacts from GitHub, verifies checksums, runs smoke tests,
# validates completions, checks binary sizes, and generates a verification report.

set -e

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
REPO_OWNER="${REPO_OWNER:-RICHPROPJC}"
REPO_NAME="${REPO_NAME:-sov-cli}"
VERSION_TAG="${1:-}"
DOWNLOAD_DIR="${DOWNLOAD_DIR:-/tmp/sov-cli-verify}"
REPORT_FILE="${REPORT_FILE:-/tmp/sov-cli-verification-report.txt}"
MIN_SIZE_BYTES="${MIN_SIZE_BYTES:-1000000}"  # Minimum 1MB
MAX_SIZE_BYTES="${MAX_SIZE_BYTES:-50000000}"  # Maximum 50MB

# Expected platforms and binary names
declare -A PLATFORMS=(
    ["linux-amd64"]="sov-cli-linux-x86_64"
    ["linux-arm64"]="sov-cli-linux-aarch64"
    ["macos-amd64"]="sov-cli-macos-x86_64"
    ["macos-arm64"]="sov-cli-macos-aarch64"
    ["windows-amd64"]="sov-cli-windows-x86_64.exe"
)

# Counters
TOTAL_CHECKS=0
PASSED_CHECKS=0
FAILED_CHECKS=0
WARNINGS=0

log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[✓]${NC} $1"
    PASSED_CHECKS=$((PASSED_CHECKS + 1))
    TOTAL_CHECKS=$((TOTAL_CHECKS + 1))
}

log_error() {
    echo -e "${RED}[✗]${NC} $1"
    FAILED_CHECKS=$((FAILED_CHECKS + 1))
    TOTAL_CHECKS=$((TOTAL_CHECKS + 1))
}

log_warning() {
    echo -e "${YELLOW}[!]${NC} $1"
    WARNINGS=$((WARNINGS + 1))
}

check() {
    TOTAL_CHECKS=$((TOTAL_CHECKS + 1))
}

print_header() {
    echo ""
    echo "======================================"
    echo "$1"
    echo "======================================"
}

# Usage
usage() {
    cat << EOF
Usage: $0 <VERSION_TAG> [OPTIONS]

Arguments:
  VERSION_TAG    Git tag to verify (e.g., v2.1.0)

Options:
  REPO_OWNER     GitHub repository owner (default: sov-matrix)
  REPO_NAME      GitHub repository name (default: sov-cli)
  DOWNLOAD_DIR   Directory for downloads (default: /tmp/sov-cli-verify)
  REPORT_FILE    Path to verification report (default: /tmp/sov-cli-verification-report.txt)
  MIN_SIZE_BYTES Minimum acceptable binary size (default: 1000000)
  MAX_SIZE_BYTES Maximum acceptable binary size (default: 50000000)

Example:
  $0 v2.1.0
  REPO_OWNER=myorg $0 v2.1.0

EOF
    exit 1
}

# Validate arguments
if [ -z "$VERSION_TAG" ]; then
    log_error "Version tag is required"
    usage
fi

# Create download directory
mkdir -p "$DOWNLOAD_DIR"
cd "$DOWNLOAD_DIR"

# Initialize report
{
    echo "sov-cli Release Verification Report"
    echo "===================================="
    echo "Version: $VERSION_TAG"
    echo "Date: $(date -u +"%Y-%m-%d %H:%M:%S UTC")"
    echo "Repository: ${REPO_OWNER}/${REPO_NAME}"
    echo ""
} > "$REPORT_FILE"

print_header "sov-cli Release Verification"
log_info "Version: $VERSION_TAG"
log_info "Repository: ${REPO_OWNER}/${REPO_NAME}"
log_info "Download directory: $DOWNLOAD_DIR"
echo ""

# ============================================================================
# Step 1: Download release artifacts
# ============================================================================
print_header "Step 1: Downloading Release Artifacts"

GITHUB_API_URL="https://api.github.com/repos/${REPO_OWNER}/${REPO_NAME}/releases/tags/${VERSION_TAG}"

log_info "Fetching release information from GitHub API..."
if ! RELEASE_INFO=$(curl -s "$GITHUB_API_URL"); then
    log_error "Failed to fetch release information from GitHub"
    exit 1
fi
check

# Check if release exists
if echo "$RELEASE_INFO" | grep -q "Not Found"; then
    log_error "Release ${VERSION_TAG} not found"
    exit 1
fi
log_success "Release ${VERSION_TAG} found"

# Download SHA256SUMS if available
SHA256SUMS_URL="https://github.com/${REPO_OWNER}/${REPO_NAME}/releases/download/${VERSION_TAG}/SHA256SUMS"
log_info "Downloading SHA256SUMS..."
if curl -sL -o SHA256SUMS "$SHA256SUMS_URL"; then
    log_success "SHA256SUMS downloaded"
else
    log_warning "SHA256SUMS not found, skipping checksum verification"
    SHA256SUMS=""
fi

# Download binaries
DOWNLOADED_BINARIES=()
for platform in "${!PLATFORMS[@]}"; do
    binary_name="${PLATFORMS[$platform]}"
    download_url="https://github.com/${REPO_OWNER}/${REPO_NAME}/releases/download/${VERSION_TAG}/${binary_name}"

    log_info "Downloading ${binary_name}..."
    if curl -sL -o "$binary_name" "$download_url"; then
        log_success "Downloaded ${binary_name}"
        DOWNLOADED_BINARIES+=("$binary_name")
    else
        log_warning "Failed to download ${binary_name} (may not exist for this platform)"
    fi
done

if [ ${#DOWNLOADED_BINARIES[@]} -eq 0 ]; then
    log_error "No binaries were downloaded"
    exit 1
fi

echo ""

# ============================================================================
# Step 2: Verify checksums
# ============================================================================
print_header "Step 2: Verifying Checksums"

if [ -n "$SHA256SUMS" ] && [ -f "SHA256SUMS" ]; then
    for binary in "${DOWNLOADED_BINARIES[@]}"; do
        if grep -q "$binary" SHA256SUMS; then
            log_info "Verifying checksum for ${binary}..."
            if sha256sum -c --ignore-missing SHA256SUMS | grep -q "${binary}: OK"; then
                log_success "Checksum valid for ${binary}"
            else
                log_error "Checksum verification failed for ${binary}"
            fi
        else
            log_warning "No checksum found for ${binary}"
        fi
    done
else
    log_warning "Checksum verification skipped (SHA256SUMS not available)"
fi

echo ""

# ============================================================================
# Step 3: Smoke tests for each binary
# ============================================================================
print_header "Step 3: Running Smoke Tests"

for binary in "${DOWNLOADED_BINARIES[@]}"; do
    echo ""
    log_info "Testing ${binary}..."

    # Make binary executable
    chmod +x "$binary" 2>/dev/null || true

    # Test 1: --help
    if ./"$binary" --help >/dev/null 2>&1; then
        log_success "${binary}: --help works"
    else
        log_error "${binary}: --help failed"
    fi

    # Test 2: --version
    VERSION_OUTPUT=$(./"$binary" version 2>/dev/null || echo "")
    if echo "$VERSION_OUTPUT" | grep -q "${VERSION_TAG#v}"; then
        log_success "${binary}: version matches tag (${VERSION_TAG#v})"
    elif [ -n "$VERSION_OUTPUT" ]; then
        log_warning "${binary}: version output doesn't match tag (got: ${VERSION_OUTPUT})"
    else
        log_error "${binary}: version command failed"
    fi

    # Test 3: doctor
    if ./"$binary" doctor >/dev/null 2>&1; then
        log_success "${binary}: doctor works"
    else
        log_warning "${binary}: doctor failed (may require config)"
    fi
done

echo ""

# ============================================================================
# Step 4: Verify shell completions
# ============================================================================
print_header "Step 4: Verifying Shell Completions"

# Test with one binary (preferably non-Windows)
TEST_BINARY=""
for binary in "${DOWNLOADED_BINARIES[@]}"; do
    if [[ ! "$binary" == *".exe" ]]; then
        TEST_BINARY="$binary"
        break
    fi
done

if [ -z "$TEST_BINARY" ]; then
    TEST_BINARY="${DOWNLOADED_BINARIES[0]}"
    log_warning "Only Windows binary available, completion tests may be limited"
fi

log_info "Testing completions with ${TEST_BINARY}..."

# Bash completion
BASH_COMPLETION_OUTPUT=$(./"$TEST_BINARY" completion bash 2>/dev/null || echo "")
if [ -n "$BASH_COMPLETION_OUTPUT" ]; then
    log_success "Bash completion generation works"
else
    log_error "Bash completion generation failed"
fi

# Zsh completion
ZSH_COMPLETION_OUTPUT=$(./"$TEST_BINARY" completion zsh 2>/dev/null || echo "")
if [ -n "$ZSH_COMPLETION_OUTPUT" ]; then
    log_success "Zsh completion generation works"
else
    log_error "Zsh completion generation failed"
fi

# Fish completion
FISH_COMPLETION_OUTPUT=$(./"$TEST_BINARY" completion fish 2>/dev/null || echo "")
if [ -n "$FISH_COMPLETION_OUTPUT" ]; then
    log_success "Fish completion generation works"
else
    log_error "Fish completion generation failed"
fi

echo ""

# ============================================================================
# Step 5: Check binary sizes
# ============================================================================
print_header "Step 5: Checking Binary Sizes"

for binary in "${DOWNLOADED_BINARIES[@]}"; do
    if [ -f "$binary" ]; then
        SIZE_BYTES=$(stat -c%s "$binary" 2>/dev/null || stat -f%z "$binary" 2>/dev/null || echo "0")
        SIZE_HUMAN=$(ls -lh "$binary" | awk '{print $5}')

        log_info "${binary}: ${SIZE_HUMAN} (${SIZE_BYTES} bytes)"

        if [ "$SIZE_BYTES" -lt "$MIN_SIZE_BYTES" ]; then
            log_error "${binary}: Too small (minimum: ${MIN_SIZE_BYTES} bytes)"
        elif [ "$SIZE_BYTES" -gt "$MAX_SIZE_BYTES" ]; then
            log_error "${binary}: Too large (maximum: ${MAX_SIZE_BYTES} bytes)"
        else
            log_success "${binary}: Size acceptable"
        fi
    fi
done

echo ""

# ============================================================================
# Step 6: Validate embedded version matches tag
# ============================================================================
print_header "Step 6: Validating Embedded Version"

EXPECTED_VERSION="${VERSION_TAG#v}"
VERSION_MISMATCH=0

for binary in "${DOWNLOADED_BINARIES[@]}"; do
    if [[ ! "$binary" == *".exe" ]]; then
        BINARY_VERSION=$(./"$binary" version 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' || echo "")

        if [ "$BINARY_VERSION" = "$EXPECTED_VERSION" ]; then
            log_success "${binary}: Embedded version matches tag"
        elif [ -n "$BINARY_VERSION" ]; then
            log_error "${binary}: Version mismatch (expected: ${EXPECTED_VERSION}, got: ${BINARY_VERSION})"
            VERSION_MISMATCH=1
        else
            log_warning "${binary}: Could not extract version"
        fi
    fi
done

echo ""

# ============================================================================
# Step 7: Test example programs (if Rust toolchain available)
# ============================================================================
print_header "Step 7: Testing Example Programs"

if command -v cargo >/dev/null 2>&1; then
    log_info "Rust toolchain found, testing examples..."

    # Change to source directory if available
    if [ -d "." ]; then
        cd .

        # Try to compile a few examples
        EXAMPLES=("basic_search" "compute_demo" "config_demo")
        COMPILED_EXAMPLES=0

        for example in "${EXAMPLES[@]}"; do
            if [ -f "examples/${example}.rs" ]; then
                log_info "Compiling ${example}..."
                if cargo build --example "$example" >/dev/null 2>&1; then
                    log_success "Example ${example} compiles"
                    COMPILED_EXAMPLES=$((COMPILED_EXAMPLES + 1))
                else
                    log_warning "Example ${example} failed to compile"
                fi
            fi
        done

        if [ $COMPILED_EXAMPLES -gt 0 ]; then
            log_success "${COMPILED_EXAMPLES} example(s) compiled successfully"
        else
            log_warning "No examples compiled successfully"
        fi
    else
        log_warning "Source directory not found, skipping example compilation"
    fi
else
    log_warning "Rust toolchain not available, skipping example compilation"
fi

echo ""

# ============================================================================
# Step 8: Generate verification report
# ============================================================================
print_header "Step 8: Verification Report"

# Append results to report
{
    echo ""
    echo "Verification Results"
    echo "===================="
    echo "Total Checks:  ${TOTAL_CHECKS}"
    echo "Passed:        ${PASSED_CHECKS}"
    echo "Failed:        ${FAILED_CHECKS}"
    echo "Warnings:      ${WARNINGS}"
    echo ""

    if [ $FAILED_CHECKS -eq 0 ]; then
        echo "Status: PASSED ✓"
        echo ""
        echo "All critical checks passed. Release ${VERSION_TAG} is verified."
    else
        echo "Status: FAILED ✗"
        echo ""
        echo "Some critical checks failed. Please review the output above."
    fi

    if [ $WARNINGS -gt 0 ]; then
        echo ""
        echo "Note: ${WARNINGS} warning(s) were issued. Review may be needed."
    fi

    echo ""
    echo "Downloaded Artifacts:"
    for binary in "${DOWNLOADED_BINARIES[@]}"; do
        if [ -f "$DOWNLOAD_DIR/$binary" ]; then
            SIZE=$(stat -c%s "$DOWNLOAD_DIR/$binary" 2>/dev/null || stat -f%z "$DOWNLOAD_DIR/$binary" 2>/dev/null || echo "?")
            echo "  - ${binary}: ${SIZE} bytes"
        fi
    done

    echo ""
    echo "Generated at: $(date -u +"%Y-%m-%d %H:%M:%S UTC")"
} >> "$REPORT_FILE"

# Display summary
echo ""
echo "======================================"
echo "Verification Summary"
echo "======================================"
echo "Total Checks:  ${TOTAL_CHECKS}"
echo -e "Passed:        ${GREEN}${PASSED_CHECKS}${NC}"
if [ $FAILED_CHECKS -gt 0 ]; then
    echo -e "Failed:        ${RED}${FAILED_CHECKS}${NC}"
else
    echo "Failed:        ${FAILED_CHECKS}"
fi
if [ $WARNINGS -gt 0 ]; then
    echo -e "Warnings:      ${YELLOW}${WARNINGS}${NC}"
else
    echo "Warnings:      ${WARNINGS}"
fi
echo ""

if [ $FAILED_CHECKS -eq 0 ]; then
    echo -e "${GREEN}======================================${NC}"
    echo -e "${GREEN}ALL CHECKS PASSED${NC}"
    echo -e "${GREEN}======================================${NC}"
    echo ""
    echo "Release ${VERSION_TAG} is verified!"
    echo ""
    echo "Full report saved to: ${REPORT_FILE}"
    exit 0
else
    echo -e "${RED}======================================${NC}"
    echo -e "${RED}VERIFICATION FAILED${NC}"
    echo -e "${RED}======================================${NC}"
    echo ""
    echo "Please review the failed checks above."
    echo "Full report saved to: ${REPORT_FILE}"
    exit 1
fi
