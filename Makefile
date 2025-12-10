.PHONY: build release install test clean help

# Default target
help:
	@echo "OpenVPN Profile Selector - Make targets:"
	@echo "  make build     - Build debug version"
	@echo "  make release   - Build optimized release version"
	@echo "  make install   - Install to ~/.local/bin"
	@echo "  make test      - Run tests"
	@echo "  make clean     - Clean build artifacts"
	@echo "  make run       - Run in dry-run mode"

# Build debug version
build:
	cargo build

# Build release version
release:
	cargo build --release

# Install to user binary directory
install: release
	@mkdir -p ~/.local/bin
	cp target/release/ovpn-select ~/.local/bin/
	@echo "Installed to ~/.local/bin/ovpn-select"
	@echo "Make sure ~/.local/bin is in your PATH"

# Run tests
test:
	cargo test

# Clean build artifacts
clean:
	cargo clean

# Run in dry-run mode (for testing)
run:
	cargo run -- --dir ./profiles --dry-run
