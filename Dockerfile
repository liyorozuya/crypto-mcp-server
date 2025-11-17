# Multi-stage build for Crypto MCP Server
FROM rust:1.78-slim as builder

WORKDIR /build

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy dependency files first for better caching
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build release binary
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN useradd -m -u 1000 crypto-mcp && \
    mkdir -p /app/logs && \
    chown -R crypto-mcp:crypto-mcp /app

# Copy binary from builder
COPY --from=builder /build/target/release/crypto_mcp /app/crypto_mcp
COPY --chown=crypto-mcp:crypto-mcp config.toml.example /app/config.toml.example

# Set permissions
RUN chmod +x /app/crypto_mcp

USER crypto-mcp

# Expose port (if needed in future)
# EXPOSE 8080

# Default command
ENTRYPOINT ["/app/crypto_mcp"]

# Health check (if stdio transport supports it)
# HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
#   CMD pgrep -f crypto_mcp || exit 1

