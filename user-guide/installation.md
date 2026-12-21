# Installation

## Prerequisites

1. **Wayland** session with `wl-clipboard` installed (`wl-paste` and `wl-copy` must be on `PATH`):
   - **Ubuntu / Debian**: `sudo apt install wl-clipboard`
   - **Fedora**: `sudo dnf install wl-clipboard`
   - **Arch**: `sudo pacman -S wl-clipboard`
2. **Rust & Cargo** (stable toolchain):
   - Install via [rustup](https://rustup.rs/) if not already available.

## Building from Source

```bash
cargo build --release
```

The compiled binary will be at `target/release/dclip`.

## Installing to `~/.local/bin/dclip`

```bash
mkdir -p ~/.local/bin
cp target/release/dclip ~/.local/bin/dclip
chmod +x ~/.local/bin/dclip
```

Ensure `~/.local/bin` is in your `PATH`.

## Setting Up `systemd --user` Service

To run `dclip daemon` automatically in the background on login, create `~/.config/systemd/user/dclip.service`:

```ini
[Unit]
Description=dclip Wayland clipboard manager daemon
After=graphical-session.target

[Service]
ExecStart=%h/.local/bin/dclip daemon
Restart=on-failure
RestartSec=2

[Install]
WantedBy=graphical-session.target
```

Enable and start the service:

```bash
systemctl --user daemon-reload
systemctl --user enable --now dclip.service
```

Check status or logs:

```bash
systemctl --user status dclip.service
journalctl --user -u dclip.service -f
```
