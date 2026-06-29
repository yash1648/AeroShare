.PHONY: all build release run test fmt lint clean install

# Default target
all: build

# Check the project
check:
	cargo check --all-features

# Build the project (debug mode)
build:
	cargo build

# Build the project (release mode)
release:
	cargo build --release --features full

# Run the project
run:
	cargo run

# Run tests
test:
	cargo test --all-features

# Format the code
fmt:
	cargo fmt

# Run clippy for linting
lint:
	cargo clippy --all-features -- -D warnings

# Clean the project
clean:
	cargo clean

# Install the binary locally
install:
	cargo install --path .
