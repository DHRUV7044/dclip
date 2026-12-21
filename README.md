# dclip

A lightweight, Windows-style (`Win+V`) Wayland clipboard manager written in Rust.

## Features

- **Background clipboard daemon (`dclip daemon`)**: Watches the Wayland clipboard via `wl-clipboard` (`wl-paste`) and records text history.
- **Interactive popup UI (`dclip ui`)**: Search, browse, pin, delete, and paste from your clipboard history with keyboard-first navigation.
- **Pinned items**: Keep frequently used snippets pinned at the top; unpinned history is capped at 50 items.
- **Atomic persistence**: History is stored safely using atomic `.tmp` + `rename` writes to prevent corruption.

## Quickstart

```bash
# Build release binary
cargo build --release

# Start the background daemon
./target/release/dclip daemon

# Open the clipboard history UI (bind this to Super+V or Ctrl+Alt+V)
./target/release/dclip ui
```

## Documentation

- **User Guide**
  - [Installation & systemd setup](user-guide/installation.md)
  - [Wayland Keyboard Shortcuts](user-guide/wayland-shortcuts.md)
  - [Usage & Controls](user-guide/usage.md)
- **Agent & Developer Guide**
  - [Architecture & Invariants](agent-guide/architecture.md)
  - [Development & Testing](agent-guide/development.md)
