# Stage A Runtime Status

> **Status snapshot:** 2026-12-26. This file records repository evidence, not intended architecture.

## Implemented in the current repository

- Rust Cargo workspace with three crates: `lwe-core`, `lwe-storage`, and `lwe-cli`.
- Basic world lifecycle and independent world state.
- World-local monotonic external entity IDs, mapped to internal ECS handles.
- Integer logical tick counter.
- In-memory event queue with stable ordering by tick, priority, and sequence.
- Initial versioned JSON save envelope and load validation.
- Typed component registry with stable schema IDs and positive versions.
- `hecs 0.11.4` runtime component storage in the Stage A branch.
- Typed component attach, owned read, update, remove, presence query, and deterministic two-component mutable iteration.
- Snapshot serialization through the LWE schema registry; restore requires the matching component registry.
- CLI example that creates, saves, reloads, and reads a typed component.
- GitHub Actions workflow configured for formatting, Clippy, workspace tests, and a diagnostic ECS comparison.

## Component data contract — validated prototype

The `feat/component-data-contract` branch replaces the first JSON/BTreeMap runtime prototype with `hecs` typed storage. The branch passed formatting, Clippy, workspace tests, and the diagnostic comparison in GitHub Actions run `51947185946` on 2026-12-26. A subsequent test-only change adds additional registry-conflict cases and is awaiting its own CI result.

Current behavior:

- `ComponentRegistry` maps stable string schema IDs and versions to concrete Rust component types.
- One Rust component type may be registered under one schema ID; conflicting versions, duplicate type registrations, and type mismatches are rejected.
- The runtime uses `hecs`; LWE retains its own monotonic external `EntityId` and maps it to internal ECS handles.
- Component data is serialized into versioned JSON snapshot entries through registered type-specific adapters.
- Restoring a snapshot requires a compatible `ComponentRegistry`; serialized data alone cannot reconstruct Rust component types.
- `for_each2_mut` provides a typed hot path for systems that mutate one component while reading another. It processes matching entities in ascending external entity-ID order.
- `get_component` returns an owned clone and is intended for occasional/random access, not high-frequency system loops.

This is an initial runtime choice, not a stable public API or permanent architecture commitment. The system scheduler, event integration, and full save/recovery path remain incomplete.

## ECS comparison notes

A diagnostic workload used 5,000 entities, two components per entity, and 20 update passes on a GitHub-hosted x86-64 Linux runner.

- The original JSON/BTreeMap prototype measured 7.177 ms setup and 81.762 ms for the update loop.
- A raw `hecs` typed query measured 0.420 ms setup and 0.082 ms for updates in that initial comparison.
- After moving to `hecs`, the LWE wrapper's ordered typed query measured 1.932 ms setup and 3.371 ms for updates; raw `hecs` measured 0.222 ms and 0.132 ms in that later run.

These are single-run diagnostic observations, not performance claims. The comparisons are not perfectly equivalent: LWE additionally maintains stable external IDs, schema checks, and deterministic entity ordering. No Apple Silicon/M1 benchmark has been run. The current choice is to use `hecs` as the runtime storage foundation while retaining LWE-owned schema identity, entity identity, snapshot format, and sequential scheduling policy.

## Not yet implemented or not yet verified

- General sequential system registration and scheduling.
- Integration between world ticks and due-event processing.
- Event queue persistence.
- Built-in module descriptors and dependency validation.
- Complete coherent-world snapshot semantics, including pending events.
- Platform-specific crash/interruption recovery guarantees.
- Stable public API or stable save-format compatibility.
- Reproducible performance baselines on the target Apple Silicon device.
- End-to-end create → mutate → advance → process event → save → reload → continue test.

## CI status

- The repository's Git transport uses SHA-256 object IDs. The default `actions/checkout` initialization used SHA-1 and failed with an object-format mismatch.
- The workflow now initializes a SHA-256 Git repository before fetching the named branch.
- Main baseline commit `8fb2f2a414b6b5b3affbe408e4b6361e35476054d163de8c374bffb90d3538a3` passed formatting, Clippy, and workspace tests in run `51945674244`.
- The typed hecs branch passed formatting, Clippy, tests, and the diagnostic comparison in run `51947185946`.
- The latest registry-conflict test addition requires a fresh CI run before it is considered verified.

## Current commands

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p lwe-cli
cargo run --release -p lwe-core --example ecs_comparison
```

Record actual command output and toolchain version when testing locally. Update this document only after checking the code and results.

## Known limitations

- The JSON save format is an initial development format, not a compatibility promise.
- The snapshot currently stores registered component data; pending events are not yet part of a coherent snapshot.
- Component restoration requires a matching typed registry supplied by the caller.
- Atomic replacement and recovery behavior require platform-specific tests.
- The CLI is a developer harness, not a production launcher.
- No performance claims or capacity guarantees are made.
