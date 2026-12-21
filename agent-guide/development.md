# Development

## Build, Test, and Lint Commands

```bash
# Run unit and integration tests
cargo test

# Run clippy lints
cargo clippy --all-targets

# Format check
cargo fmt --check

# Build release binary
cargo build --release
```

## Guidelines for Extending `dclip` Safely

1. **Preserve core invariants**:
   - Keep the 50-unpinned entry cap enforced in `model.rs`.
   - Keep all disk writes atomic (`.tmp` + `rename`) in `storage.rs`.
2. **Keep modules focused**:
   - Put data/state logic in `model.rs`, I/O in `storage.rs`, Wayland watching in `daemon.rs`, and presentation/input handling in `ui.rs`.
3. **Avoid panics on external I/O**:
   - Handle missing `wl-paste`/`wl-copy` binaries, empty clipboards, and missing/corrupt history files gracefully.
4. **Verify before finishing**:
   - Run `cargo test` and `cargo clippy --all-targets` after making changes.
