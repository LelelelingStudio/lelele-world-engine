# Stage A Runtime — Initial Implementation

Copyright (c) 2026 Leleleling Studio. Licensed under Apache-2.0.

This change introduces the first executable baseline, not a completed Stage A engine.

## Included

- Rust stable Cargo workspace with Core, Storage, and CLI crates.
- Basic world lifecycle and independent world state.
- Monotonic world-local entity identifiers.
- Integer logical ticks.
- Ordered in-memory event queue.
- Versioned JSON save envelope and validated load.
- Minimal CLI demonstration.
- GitHub Actions formatting, lint, and test workflow.

## Known limitations

- Components, schema registry, system scheduling, and module descriptors are not implemented yet.
- Event queue persistence and integration with world ticks are not implemented yet.
- The save format is an initial development format, not a compatibility promise.
- Atomic replacement behavior varies by platform; this baseline needs platform-specific recovery tests.
- No performance claims are made.
- The CLI is a developer demonstration, not a production launcher.

Run from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p lwe-cli
```
