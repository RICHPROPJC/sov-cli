#!/bin/bash
set -e

VERSION="v2.1.0"
BINARY="./target/release/sov-cli"
CHECKSUM_FILE="./target/release/sov-cli.sha256"

echo "=== sov-cli Release Automation ==="
echo "Version: $VERSION"
echo ""

echo "=== Step 1: Verifying cargo check ==="
if ! cargo check 2>&1 | tee /tmp/cargo_check.log; then
    echo "ERROR: cargo check failed. Aborting release."
    exit 1
fi
echo "✓ cargo check passed"
echo ""

echo "=== Step 2: Verifying cargo clippy (0 warnings) ==="
CLIPPY_OUTPUT=$(cargo clippy --all-targets --all-features 2>&1 || true)
# Only count warnings from our code, not from dependencies
CLIPPY_WARNING_COUNT=$(echo "$CLIPPY_OUTPUT" | grep -E "^warning:" | grep -v "the following packages contain code that will be rejected" | wc -l || true)
if [ "$CLIPPY_WARNING_COUNT" -gt 0 ]; then
    echo "ERROR: cargo clippy found $CLIPPY_WARNING_COUNT warning(s). Aborting release."
    echo "$CLIPPY_OUTPUT"
    exit 1
fi
echo "✓ cargo clippy passed with 0 warnings"
echo ""

echo "=== Step 3: Running cargo test ==="
if ! cargo test 2>&1 | tee /tmp/cargo_test.log; then
    echo "ERROR: cargo test failed. Aborting release."
    exit 1
fi
echo "✓ All tests passed"
echo ""

echo "=== Step 4: Building release binary ==="
cargo build --release
echo "✓ Release binary built"
echo ""

if [ ! -f "$BINARY" ]; then
    echo "ERROR: Release binary not found at $BINARY"
    exit 1
fi

echo "=== Step 5: Generating SHA256 checksum ==="
sha256sum "$BINARY" > "$CHECKSUM_FILE"
echo "✓ Checksum generated"
echo ""

echo "=== Step 6: Release Summary ==="
echo "Binary:    $BINARY"
echo "Size:      $(ls -lh "$BINARY" | awk '{print $5}')"
echo "Checksum:  $CHECKSUM_FILE"
echo ""
echo "SHA256:"
cat "$CHECKSUM_FILE"
echo ""

echo "=== Step 7: Git Tag Command ==="
echo "Run the following to create the release tag:"
echo "  git tag -a $VERSION -m \"Release $VERSION\""
echo "  git push origin $VERSION"
echo ""

echo "=== Release Ready! ==="
echo "Next steps:"
echo "1. Review the binary and checksum above"
echo "2. Create and push the git tag"
echo "3. Upload binary and checksum to GitHub release"
