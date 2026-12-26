# Stage A Runtime Status

> **Status snapshot:** 2026-12-26. This file records repository evidence, not intended architecture.

## Implemented in the current repository

- Rust Cargo workspace with three crates: `lwe-core`, `lwe-storage`, and `lwe-cli`.
- Basic world lifecycle and independent world state.
- World-local monotonic entity ID allocation.
- Integer logical tick counter.
- In-memory event queue with stable ordering by tick, priority, and sequence.
- Initial versioned JSON save envelope and load validation.
- Minimal CLI demonstration.
- GitHub Actions workflow configured for formatting, Clippy, and tests.

## Not yet implemented or not yet verified

- Component schema registry and component storage/query API.
- System scheduling and execution.
- Integration between world ticks and event processing.
- Event queue persistence.
- Built-in module descriptors and dependency validation.
- Complete coherent-world snapshot semantics.
- Platform-specific crash/interruption recovery guarantees.
- Stable public API or stable save-format compatibility.
- Reproducible performance baselines or capacity claims.
- End-to-end create → mutate → advance → save → reload → continue test.

## CI status

The first recorded GitHub Actions run for the current `main` commit failed during the `actions/checkout` step. Rust toolchain setup, formatting, Clippy, and tests were skipped. Therefore, CI has **not** verified the current code. This is an infrastructure/workflow failure state, not evidence that Rust checks passed or failed.

## Current commands

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p lwe-cli
```

Record actual command output and toolchain version when testing locally. Update this document only after checking the code and results.

## Known limitations

- The JSON save format is an initial development format, not a compatibility promise.
- Atomic replacement and recovery behavior require platform-specific tests.
- The CLI is a developer harness, not a production launcher.
- No performance claims are made.
