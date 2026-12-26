# Default recipe: list available commands
default:
    @just --list

# Run the game (release build for smooth gameplay)
run:
    cargo run --release

# Run the game in debug mode
dev:
    cargo run

# Build release binary
build:
    cargo build --release

# Run unit tests
test:
    cargo test

# Type-check without building
check:
    cargo check

# Run clippy linter
lint:
    cargo clippy --all-targets -- -D warnings

# Format code
fmt:
    cargo fmt

# Clean build artifacts
clean:
    cargo clean
