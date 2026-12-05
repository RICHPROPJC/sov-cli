# Stage 1: Builder
# This stage compiles the sov-cli binary with all optimizations enabled
FROM rust:slim as builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libxdo-dev \
    libx11-dev \
    libxtst-dev \
    && rm -rf /var/lib/apt/lists/*

# Set working directory for build
WORKDIR /build

# Copy manifests first for better Docker layer caching
COPY Cargo.toml Cargo.lock ./
COPY build.rs ./

# Copy source code
COPY src ./src
COPY examples ./examples

# Build release binary with optimizations
# Note: desktop feature is enabled by default if dependencies are available
RUN cargo build --release --features desktop

# Stage 2: Runtime
# Minimal runtime image with just the compiled binary
FROM debian:stable-slim

# Install runtime dependencies for desktop automation features
RUN apt-get update && apt-get install -y \
    libxdo3 \
    libx11-6 \
    libxtst6 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && apt-get clean

# Create a non-root user for running the application
RUN useradd -m -u 1000 -s /bin/bash sovuser

# Set working directory
WORKDIR /home/sovuser

# Copy the binary from builder stage
COPY --from=builder /build/target/release/sov-cli /usr/local/bin/sov-cli

# Set ownership of the binary
RUN chown -R sovuser:sovuser /home/sovuser

# Switch to non-root user
USER sovuser

# Volume mount for configuration files
# Allows users to mount their config directory at runtime
VOLUME ["/home/sovuser/.config"]

# Set environment variables for config location
ENV SOV_CONFIG_HOME=/home/sovuser/.config/sov-cli

# Set entrypoint
ENTRYPOINT ["sov-cli"]

# Default command shows help
CMD ["--help"]
