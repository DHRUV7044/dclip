# Architecture

This document is written for any AI coding agent (Claude, Gemini, Antigravity, Codex, etc.) working on `dclip`.

## Module Map

- `src/main.rs`: CLI entry point (`dclip daemon`, `dclip ui`) and subcommand dispatch.
- `src/model.rs`: Core data structures for clipboard entries, pinned state, and history list operations.
- `src/storage.rs`: Persistence layer reading/writing clipboard history to disk.
- `src/daemon.rs`: Background clipboard watcher using `wl-clipboard` (`wl-paste`) to capture new clipboard content.
- `src/ui.rs`: Interactive popup UI for searching, navigating, pinning, deleting, clearing unpinned entries, and copying back via `wl-copy`.

## Data Flow

1. **Capture (`daemon.rs` -> `model.rs` -> `storage.rs`)**:
   - `dclip daemon` monitors the Wayland clipboard via `wl-paste`.
   - New non-empty text entries are deduplicated/promoted and added to the history model.
   - The updated history is persisted atomically to disk.
2. **Selection (`ui.rs` <- `storage.rs` -> `wl-copy`)**:
   - `dclip ui` loads history from `storage.rs` and renders the interactive list.
   - User actions (pin, delete, clear unpinned) update the model and persist to disk.
   - Selecting an entry (`Enter`) writes it to the Wayland clipboard via `wl-copy` and exits.

## Key Invariants

- **50-unpinned cap**: Unpinned history is bounded to at most 50 entries. Pinned entries are never evicted by this cap.
- **Atomic writes**: `storage.rs` writes to a temporary `.tmp` file and calls `rename` to atomically replace the target file, preventing partial/corrupted state on crash.
- **Bounded memory**: History size and entry handling are bounded so the daemon and UI remain lightweight.
- **Wayland `wl-clipboard` usage**: Clipboard integration relies on `wl-paste` and `wl-copy` rather than X11 APIs.
