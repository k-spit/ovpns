# OpenVPN Profile Selector (TUI)

A small terminal UI (TUI) tool that lets you **select an OpenVPN profile using arrow keys** and then **launch OpenVPN** with the selected configuration from a directory.

## Features

- Lists profiles from a directory (default: `./profiles` or your configured path)
- Navigate with **↑ / ↓** arrow keys
- Press **Enter** to select and connect
- Press **q** or **Esc** to quit
- Scroll support for large profile lists
- Alphabetical sorting; ignores hidden files
- Supports `.ovpn` (optionally `.conf` depending on implementation)
- Two modes:
  - **Dry run**: prints the OpenVPN command without executing
  - **Run**: executes OpenVPN (often via `sudo`)
- Graceful stop: **Ctrl+C** to stop OpenVPN and return/exit cleanly

---

## Build

To build the project from source:

```bash
# Build debug version
cargo build

# Build optimized release version
cargo build --release

# Or use make
make release
```

The compiled binary will be at `target/release/ovpn-select`.

---

## Requirements

- Linux terminal
- `openvpn` installed and available in `PATH`

### Install OpenVPN

Debian/Ubuntu:
```bash
sudo apt update
sudo apt install -y openvpn
```

Fedora:
```bash
sudo dnf install -y openvpn
```

Arch:
```bash
sudo pacman -S openvpn
```

---

## Profiles Directory

Place your OpenVPN config profiles in a folder, e.g.:

```
profiles/
  work.ovpn
  home.ovpn
  client-1.ovpn
```

By default, the program loads from either:
- `./profiles` (relative to where you run it), or
- a directory you pass in with `--dir`, or
- the `OVPN_PROFILE_DIR` environment variable

Hidden files are ignored.

> **Note on Certificate Paths**: The tool automatically runs OpenVPN from the directory containing your `.ovpn` file. This means relative paths for certificates (e.g., `ca.crt`, `client.crt`, `client.key`) in your config files will work correctly without modification.

---

## Usage

### Dry run (recommended first)
Prints the exact OpenVPN command that would be executed:

```bash
./ovpn-select --dir ./profiles
```

or explicitly:

```bash
./ovpn-select --dir ./profiles --dry-run
```

### Run mode
Actually executes OpenVPN:

```bash
./ovpn-select --dir ./profiles --run
```

> Note: Many OpenVPN setups require root privileges.
> If the tool uses `sudo openvpn ...`, you may be prompted for your password.

---

## Controls

- **↑ / ↓**: move selection
- **Enter**: connect using selected profile
- **q** or **Esc**: quit
- **Ctrl+C**: stop OpenVPN when running

---

## Configuration

### CLI Flags

- `--dir <path>`: profiles directory
- `--run`: execute OpenVPN
- `--dry-run`: only print the command (default if `--run` is not set)

Example:

```bash
OVPN_PROFILE_DIR=/etc/openvpn/profiles ./ovpn-select --run
```

### Environment Variable

- `OVPN_PROFILE_DIR`: sets default profile directory if `--dir` is not provided

---

## What command gets executed?

Typical execution looks like:

```bash
sudo openvpn --config /path/to/profile.ovpn
```

In **dry run** mode, the tool prints exactly what it would run.

---

## Troubleshooting

### “openvpn not found”
Install OpenVPN and ensure it’s in your `PATH`:

```bash
which openvpn
openvpn --version
```

### “No profiles found”
- Make sure your directory contains `.ovpn` (and possibly `.conf`) files
- Confirm the directory path passed via `--dir` or `OVPN_PROFILE_DIR`

### Permission issues
Many configs require root:
- run with `--run` and allow `sudo`, or
- run the entire program with elevated privileges (not recommended unless necessary)

---

## Security Notes

- Treat `.ovpn` files as sensitive configuration (certs/keys/remote endpoints).
- Only run profiles you trust.
- Consider using least-privilege and avoid storing private keys in world-readable locations.

---

## Installation

### Install from Source

```bash
# Build and install to ~/.local/bin
make install
```

Make sure `~/.local/bin` is in your `PATH`:
```bash
export PATH="$HOME/.local/bin:$PATH"
# Add to ~/.bashrc or ~/.zshrc to make permanent
```

Then you can run from anywhere:
```bash
ovpn-select --dir /path/to/profiles --run
```

---

## License

Add your license here (e.g., MIT).