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

## Component data contract — implementation in progress

A first implementation is present on the `feat/component-data-contract` branch, but it has not yet passed Rust formatting, Clippy, or tests in CI. It currently includes:

- Stable string schema IDs with positive versions and conflicting-version rejection.
- Entity-owned JSON component values behind World methods.
- Attach, owned read, replace/update, remove, and component-presence query operations.
- Validation for unknown entities/schemas, duplicate attachment, and malformed snapshots.
- Component schema and values included in WorldSnapshot; new snapshot fields default when reading earlier development snapshots.
- Component mutation is limited to running or paused worlds.

This is an initial internal prototype, not a stable public API or a final ECS choice. A comparison with a mature ECS library remains required before making a long-term storage decision.

## Not yet implemented or not yet verified

- Component data implementation has not yet been verified by compiler, formatter, Clippy, or tests.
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
