# ==============================================================================
# Stage 1: Build the statically-linked Rust binary (Multi-stage build)
# ==============================================================================
# Using Alpine Rust image with musl libc to produce a static standalone executable

# hadolint global ignore=DL3018
FROM rust:1.80-alpine AS builder

# Install required build dependencies for musl static linking
RUN apk add --no-cache musl-dev

WORKDIR /app

# Optimize Docker layer caching: compile dependencies first
COPY Cargo.toml Cargo.lock* ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy actual application source code and compile release binary
COPY src ./src
# Touch main.rs to force cargo to recompile the binary with actual code
RUN touch src/main.rs && cargo build --release

# ==============================================================================
# Stage 2: Minimal runtime image (Google Distroless Static)
# ==============================================================================
# Distroless contains only your application and runtime dependencies.
# It does not contain package managers, shells, or any other programs
# usually found in Linux distributions, drastically reducing attack surface.
# The ":nonroot" variant automatically sets the user to nonroot (uid: 65532).
FROM gcr.io/distroless/static-debian12:nonroot

# Copy static binary from builder into runtime container
COPY --from=builder --chown=nonroot:nonroot /app/target/release/cyber-rust-cicd /usr/local/bin/cyber-rust-cicd

# Use non-root user (best practice: never run containers as root)
USER nonroot:nonroot

# Entrypoint for the binary
ENTRYPOINT ["/usr/local/bin/cyber-rust-cicd"]

