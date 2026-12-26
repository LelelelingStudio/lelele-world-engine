# Stage A Runtime Status

> **Status snapshot:** 2026-12-26. This file records repository evidence, not intended architecture.

## Implemented in the current repository

- Rust Cargo workspace with three crates: `lwe-core`, `lwe-storage`, and `lwe-cli`.
- Basic world lifecycle and independent world state.
- World-local monotonic external entity IDs mapped to internal ECS handles.
- Integer logical tick counter.
- Typed component registry with stable schema IDs and positive versions.
- `hecs 0.11.4` runtime component storage.
- Typed component attach, owned read, update, remove, presence query, and deterministic two-component mutable iteration.
- LWE-owned component snapshot adapters; restore requires the matching typed component registry.
- Deterministic sequential system scheduler ordered by explicit priority and registration sequence.
- Unified tick runner with documented phase order: increment tick → process due events → run systems; includes a multi-tick helper.
- System read/write schema declarations validated against the registry and enforced by SystemContext for the component operations it exposes.
- Versioned event queue integrated into World snapshots.
- Typed event handler registry and tick-by-tick due-event processing.
- Event ordering by tick, descending priority, then sequence.
- Same-tick event processing budget, event cancellation, and explicit handler failure behavior.
- CLI scenario that runs a movement system, schedules an event, advances ticks, saves, reloads, resumes, processes another event, and saves again.
- Save-file validation tests for truncated JSON, unsupported versions, invalid snapshots, serialization failures, and failed destination replacement.
- Unique same-directory temporary save files created with create-new semantics, validated before replacement, and cleaned up on failure.
- GitHub Actions workflow for formatting, Clippy, workspace tests, CLI end-to-end execution, and a diagnostic ECS comparison.

## Current validation

Latest code commit `e4844e836489e87b0ee0bfd7a8efa220b31090b77abd6893a69c62dc6bd6f7f7` passed all configured checks in GitHub Actions run `51950517483` on 2026-12-26:

- Rust formatting
- Clippy with warnings denied
- Workspace tests
- CLI end-to-end save/reload/resume scenario
- Diagnostic ECS comparison

The CLI scenario reported: seed 2026, tick 11, one entity, 11 movement-system executions, two events processed (one after reload), final position (35, 26).

## Component runtime and ECS choice

The Stage A branch uses `hecs 0.11.4` for typed runtime component storage.

- `ComponentRegistry` maps stable string schema IDs and versions to concrete Rust component types.
- One Rust component type may be registered under one schema ID; conflicting versions, duplicate type registrations, and type mismatches are rejected.
- LWE retains monotonic external `EntityId` values and maps them to internal ECS handles.
- Component values are serialized into versioned JSON snapshot entries through registered type-specific adapters.
- Restoring a snapshot requires a compatible `ComponentRegistry`; serialized data alone cannot reconstruct Rust component types.
- `for_each2_mut` is the intended hot path for a system that mutates one component while reading another. Matching entities are processed in ascending external entity-ID order.
- `get_component` returns an owned clone and is intended for occasional/random access, not high-frequency system loops.

This is a reversible implementation choice, not a stable public API or permanent architecture commitment.

## ECS comparison notes

A diagnostic workload used 5,000 entities, two components per entity, and 20 update passes on a GitHub-hosted x86-64 Linux runner.

- The original JSON/BTreeMap prototype measured 7.177 ms setup and 81.762 ms for the update loop.
- A raw `hecs` typed query measured 0.420 ms setup and 0.082 ms for updates in that initial comparison.
- The LWE ordered typed query has additional stable-ID mapping, schema checks, and deterministic sorting. A later run measured 1.947 ms setup and 3.360 ms for LWE's ordered query versus 0.228 ms and 0.127 ms for raw `hecs`.

These are single-run diagnostic observations, not performance claims. The comparisons are not perfectly equivalent. No Apple Silicon/M1 benchmark has been run.

## Event processing contract

- Events persist tick, priority, sequence, stable event type ID, schema version, and JSON payload.
- Due events are ordered by ascending tick, descending priority, then ascending sequence.
- `World::advance` advances the clock only. It does not process events.
- `World::advance_with_events` advances one tick at a time and processes due events with a caller-supplied per-tick budget.
- Events scheduled by handlers for the current tick can be processed in the same tick, but the budget prevents unbounded chains.
- Unknown handlers and version mismatches leave the event queued and return an error.
- A handler failure consumes that event, stops processing, and returns an error. No automatic retry or rollback is performed.
- Budget exhaustion leaves remaining due events queued.
- Pending events and their sequence allocator are included in snapshots. Event handler registrations are application-owned and must be registered again after loading.

## Not yet implemented or not yet verified

- Broader SystemContext operations for structural changes such as spawning entities and attaching/removing components; current context supports declared reads, updates, and typed iteration.
- Built-in module descriptors and dependency validation.
- Strict file-size/count limits and a documented save-format migration policy.
- Hard process-termination/power-loss tests and platform-specific replacement behavior verification.
- Platform-specific crash/interruption recovery guarantees.
- Stable public API or stable save-format compatibility.
- Reproducible performance baselines on the target Apple Silicon device.
- Bounded soak testing and memory-growth measurements.

## CI status

- The repository's Git transport uses SHA-256 object IDs. The default `actions/checkout` initialization used SHA-1 and failed with an object-format mismatch.
- The workflow now initializes a SHA-256 Git repository before fetching the named branch.
- Main baseline commit `8fb2f2a414b6b5b3affbe408e4b6361e35476054d163de8c374bffb90d3538a3` passed formatting, Clippy, and workspace tests in run `51945674244`.
- The latest typed ECS, access-controlled scheduler, unified tick runner, event, storage-failure, and CLI branch passed all configured checks in run `51950517483`.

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
- Component restoration requires a matching typed registry supplied by the caller.
- Event handler registrations are not persisted; the application must register handlers before processing restored events.
- System closures do not receive direct World access; SystemContext enforces declarations for its exposed component APIs. It does not yet expose entity spawning or component attach/remove operations.
- System and event handler failures do not roll back earlier world mutations.
- Temporary files are uniquely created in the destination directory and validated before replacement. Cross-platform rename-over-existing-file and parent-directory durability behavior are not yet verified.
- Save loading currently reads the full file into memory; no explicit maximum save-file size is enforced.
- The CLI is a developer harness, not a production launcher.
- No performance claims or capacity guarantees are made.
