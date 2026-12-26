# Stage A Implementation Plan

> **Status:** active implementation plan. The initial workspace exists; remaining work is tracked against code and tests, not document completion.

## Goal

Complete one small, headless, local-first runtime path:

`create world → create entities/components → query/update → advance ticks → process event → save → close → load → verify → continue`

A successful compile or isolated demo is not Stage A completion.

## Phase 0 — Verify the existing baseline

- [ ] Run formatting, Clippy, and workspace tests locally (not available in the current editing environment).
- [x] Fix code failures found by CI.
- [x] Diagnose the checkout failure: repository Git object format is SHA-256; initialize CI's local repository with SHA-256 before fetching.
- [x] Record CI toolchain, OS, commit, commands, and results in the runtime status document.
- [x] Review the new runtime dependency and its MIT OR Apache-2.0 licensing.

**Exit gate:** passed in GitHub Actions for the main baseline and typed hecs branch. Local-device verification remains outstanding.

## Phase 1 — Component data contract

- [x] Define the smallest useful component schema identity and version (prototype: stable string ID plus positive version).
- [x] Define ownership and mutation rules (owned reads; mutations pass through World methods).
- [x] Implement attach, read, update, remove, and query operations (prototype implementation on `feat/component-data-contract`).
- [x] Add initial validation and failure-path tests (compiler/CI verification still pending).
- [x] Compare a mature ECS crate with the initial internal prototype using a representative workload; select hecs for the current runtime prototype, while keeping the decision reversible.

**Exit gate:** passed for the current prototype in CI. This does not make the public API or save format stable.

## Phase 2 — Simple system execution

- [x] Implement a sequential system/query pass with explicit order and registration sequence.
- [x] Declare required read/write component schemas and validate declarations against the world registry. These are metadata, not enforced access guards yet.
- [x] Define stable behavior where ordering matters: systems run by order then registration sequence; typed query iteration uses ascending external entity ID.
- [x] Test independent world instances, owned-read mutation boundaries, schema validation, and failure-stop behavior.

**Exit gate:** passed in CI. The CLI runs a movement system, advances the logical clock, saves, reloads with the typed registry, and verifies the resulting component. Parallel scheduling is not included.

## Phase 3 — Time and events

- [ ] Connect tick advancement to due-event processing.
- [ ] Define event identity, schema version, priority, sequence, and failure behavior.
- [ ] Bound same-tick event creation and processing.
- [ ] Define whether failed events retry, stop, or enter a failed state.
- [ ] Add tests for ordering, cancellation, handler failure, and bounded execution.

**Exit gate:** a fixed test scenario advances ticks and processes a traceable event without unbounded loops or false success reports.

## Phase 4 — Complete save/load for the vertical slice

- [ ] Define the minimum coherent snapshot contents.
- [ ] Persist world identity, tick, entity allocator, component data, and pending events required by the scenario.
- [ ] Validate lengths, counts, versions, IDs, and integrity before activation.
- [ ] Load into a temporary candidate world and activate only after validation.
- [ ] Preserve the previous known-good save when writing or loading fails.
- [ ] Test malformed, truncated, unsupported, and interrupted-save cases.
- [ ] Document unknown-field and migration behavior.

**Exit gate:** create → mutate → advance → save → close → load → verify → continue passes; failure tests preserve the last known-good save.

## Phase 5 — Minimal diagnostics and CLI scenario

- [ ] Show world status, tick, entity count, event result, and save/load outcome.
- [ ] Use actionable error messages.
- [ ] Keep the CLI small; do not build a full launcher or editor.
- [ ] Ensure diagnostics do not expose secrets or unrelated private data.

**Exit gate:** a contributor can run the vertical slice and understand its result from CLI output.

## Phase 6 — Test, measure, and review

- [ ] Add end-to-end and failure-injection tests.
- [ ] Record a small representative workload and seed.
- [ ] Measure startup, tick processing, entity iteration, memory, and save/load size/time.
- [ ] Run a bounded soak test and check for unbounded memory growth.
- [ ] Record device, OS, Rust version, build profile, commit, workload, and method.
- [ ] Review dependencies and architecture against simpler alternatives.

**Exit gate:** Stage A acceptance checklist passes and measurements are reproducible enough to guide the next decision.

## Explicitly out of Stage A

3D, renderer, full city/society simulation, NPC AI, large language models, multiplayer, distributed computing, cloud services, dynamic third-party plugins, marketplace, editor, custom programming language, and custom binary storage format.

## Definition of Done

A task is complete only when code exists and behavior is tested, relevant failure paths are covered, data-integrity rules are upheld, formatting/lint/tests pass, resource behavior is bounded or measured, and status documentation is updated honestly.
