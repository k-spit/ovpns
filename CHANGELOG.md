# Changelog

All notable changes to the OpenVPN Profile Selector project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-12-10

### Added
- Initial release of OpenVPN Profile Selector TUI
- Terminal UI for selecting OpenVPN profiles using arrow keys
- Recursive profile discovery supporting nested directory structures
- Smart profile naming (uses parent directory name for `openvpn.ovpn` files)
- Dual execution modes: dry-run (default) and run mode
- CLI argument parsing with clap (supports `--dir`, `--run`, `--dry-run`)
- Environment variable support via `OVPN_PROFILE_DIR`
- Graceful signal handling (Ctrl+C to stop OpenVPN)
- Working directory handling for proper certificate path resolution
- Alphabetical profile sorting
- Hidden file filtering (files starting with `.`)
- Optimized release builds with LTO and stripping
- Makefile with convenient build targets
- Comprehensive README with usage instructions
- `.gitignore` for profiles directory and build artifacts

### Technical Details
- Built with Rust 2021 edition
- TUI framework: ratatui 0.28
- Terminal handling: crossterm 0.28
- CLI parsing: clap 4.5
- Error handling: anyhow 1.0

### Notes
- OpenVPN profiles should have certificate files (ca.crt, client.crt, client.key) and password files referenced with relative paths from the profile directory
- The tool automatically executes OpenVPN from the profile directory to ensure relative paths work correctly
