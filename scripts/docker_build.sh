#!/usr/bin/env bash
# docker_build.sh — Docker Build Automation for sov-cli
#
# Usage:
#   ./scripts/docker_build.sh                    # Build amd64 only
#   ./scripts/docker_build.sh --push             # Build and push to registry
#   ./scripts/docker_build.sh --multi-arch       # Build for amd64 + arm64
#   ./scripts/docker_build.sh --push --multi-arch # Build multi-arch and push
#
# Environment Variables:
#   DOCKER_REGISTRY    - Docker registry (default: ghcr.io/sov-matrix)
#   IMAGE_NAME         - Image name (default: sov-cli)
#   VERSION            - Version tag (default: from Cargo.toml or "latest")

set -e

# Default values
PUSH=false
MULTI_ARCH=false
DOCKER_REGISTRY="${DOCKER_REGISTRY:-ghcr.io/sov-matrix}"
IMAGE_NAME="${IMAGE_NAME:-sov-cli}"

# Get version from Cargo.toml
if [ -f "Cargo.toml" ]; then
    VERSION=$(grep "^version = " Cargo.toml | head -1 | sed 's/version = "\(.*\)"/\1/')
else
    VERSION="latest"
fi

# Parse arguments
for arg in "$@"; do
    case $arg in
        --push) PUSH=true ;;
        --multi-arch) MULTI_ARCH=true ;;
        --clean)
            echo "Cleaning old images..."
            docker image prune -f
            ;;
        -h|--help)
            echo "Usage: $0 [--push] [--multi-arch] [--clean] [-h|--help]"
            echo "  --push        Push image to registry after build"
            echo "  --multi-arch  Build for multiple architectures (amd64, arm64)"
            echo "  --clean       Remove old/dangling images after build"
            echo "  -h, --help    Show this help message"
            echo "Environment: DOCKER_REGISTRY, IMAGE_NAME, VERSION"
            exit 0
            ;;
        *)
            echo "Unknown option: $arg"
            echo "Use -h or --help for usage"
            exit 1
            ;;
    esac
done

FULL_TAG="${DOCKER_REGISTRY}/${IMAGE_NAME}:${VERSION}"
LATEST_TAG="${DOCKER_REGISTRY}/${IMAGE_NAME}:latest"

echo "=== Docker Build for sov-cli ==="
echo "Version: $VERSION"
echo "Registry: $DOCKER_REGISTRY"
echo "Multi-arch: $MULTI_ARCH"
echo "Push: $PUSH"
echo ""

# Check Docker availability
if ! command -v docker &> /dev/null || ! docker info &> /dev/null; then
    echo "Error: Docker not available or not running"
    exit 1
fi

# Multi-arch build
if [ "$MULTI_ARCH" = true ]; then
    if ! docker buildx version &> /dev/null; then
        echo "Error: docker buildx required for multi-arch builds"
        exit 1
    fi

    echo "Building multi-arch image (linux/amd64, linux/arm64)..."
    BUILD_START=$(date +%s)

    docker buildx build \
        --platform linux/amd64,linux/arm64 \
        -t "$FULL_TAG" \
        -t "$LATEST_TAG" \
        -f Dockerfile \
        ${PUSH:+--push} \
        .

    BUILD_END=$(date +%s)
    echo "Multi-arch build completed in $((BUILD_END - BUILD_START))s"

    if [ "$PUSH" = false ]; then
        echo "Note: Multi-arch builds without --push don't create local images"
    fi
else
    # Single architecture build
    echo "Building Docker image..."
    BUILD_START=$(date +%s)

    docker build -t "$FULL_TAG" -f Dockerfile .

    BUILD_END=$(date +%s)
    echo "Build completed in $((BUILD_END - BUILD_START))s"

    docker tag "$FULL_TAG" "$LATEST_TAG"

    # Get image info
    IMAGE_ID=$(docker images -q "${IMAGE_NAME}:${VERSION}")
    SIZE=$(docker images "${IMAGE_NAME}:${VERSION}" --format "{{.Size}}")

    # Run smoke tests
    echo ""
    echo "Running smoke tests..."
    docker run --rm "$FULL_TAG" --version && echo "version: PASS" || exit 1
    docker run --rm "$FULL_TAG" --help &> /dev/null && echo "help: PASS" || exit 1
    docker run --rm "$FULL_TAG" doctor &> /dev/null && echo "doctor: PASS" || exit 1

    # Push if requested
    if [ "$PUSH" = true ]; then
        echo ""
        echo "Pushing to registry..."
        docker push "$FULL_TAG"
        docker push "$LATEST_TAG"
    fi
fi

# Print summary
echo ""
echo "=== Build Summary ==="
echo "Image Tag: $FULL_TAG"
echo "Latest Tag: $LATEST_TAG"
if [ "$MULTI_ARCH" = false ]; then
    echo "Image ID: $IMAGE_ID"
    echo "Image Size: $SIZE"
fi
echo ""
echo "Usage: docker run --rm -v \$(pwd)/config:/home/sovuser/.config/sov-cli $FULL_TAG"
echo "=== Done! ==="
