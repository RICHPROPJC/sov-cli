#!/bin/bash
set -e

echo "=== Building sov-cli release ==="
cargo build --release

BINARY="./target/release/sov-cli"

echo ""
echo "=== Running smoke tests on binary ==="

echo "Testing: $BINARY --version"
$BINARY --version

echo ""
echo "Testing: $BINARY --help"
$BINARY --help

echo ""
echo "Testing: $BINARY config"
$BINARY config

echo ""
echo "=== Stripping binary to reduce size ==="
strip $BINARY

echo ""
echo "=== Verifying stripped binary still works ==="

echo "Testing (stripped): $BINARY --version"
$BINARY --version

echo ""
echo "Testing (stripped): $BINARY --help"
$BINARY --help

echo ""
echo "=== Build complete! ==="
echo "Binary: $BINARY"
ls -lh $BINARY
