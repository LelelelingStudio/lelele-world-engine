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
- [x] Declare required read/write component schemas, validate them against the world registry, and enforce access through restricted SystemContext methods.
- [x] Define stable behavior where ordering matters: systems run by order then registration sequence; typed query iteration uses ascending external entity ID.
- [x] Test independent world instances, owned-read mutation boundaries, schema validation, and failure-stop behavior.

**Exit gate:** passed in CI. The CLI runs a movement system, advances the logical clock, saves, reloads with the typed registry, and verifies the resulting component. Parallel scheduling is not included.

## Phase 3 — Time and events

- [x] Connect tick advancement to due-event processing through advance_with_events; keep advance explicitly clock-only.
- [x] Add one unified tick runner with fixed phase order: increment tick, process due events, then run sequential systems.
- [x] Define event identity, schema version, priority, sequence, payload, and processing reports.
- [x] Bound same-tick event creation and processing with a per-tick event budget.
- [x] Define failure behavior: unknown handlers and version mismatches keep the event queued; handler failure consumes the event, stops processing, and reports the error. No automatic retry or rollback.
- [x] Add tests for ordering, cancellation, handler failure, version mismatch, same-tick chains, budget exhaustion, and pending-event persistence.

**Exit gate:** passed in CI. The CLI scenario runs systems on each tick, processes scheduled events, saves, reloads, resumes, runs another complete tick, and saves the continued world.

## Phase 4 — Complete save/load for the vertical slice

- [x] Define the current snapshot contents: seed, tick, entity allocator, entities, component schemas/data, and pending events.
- [x] Persist component data and pending events; restore requires the matching component registry.
- [x] Validate duplicate IDs, allocator state, schema versions, component ownership, and event sequence state before activation.
- [x] Load into a candidate World and return it only after validation.
- [x] Write to a temporary file, read it back, validate it, then replace the destination.
- [x] Test truncated JSON, unsupported format versions, invalid snapshots, snapshot-serialization failure, and failed destination replacement. The known-good save remains unchanged on preflight failure; failed replacement cleans its temporary file.
- [ ] Define and document unknown-field and migration behavior; current format remains experimental.
- [ ] Verify replace-existing behavior and durability on macOS and Windows; hard process-termination/power-loss testing is not yet performed.

**Exit gate:** the successful path and current storage failure tests pass in CI. Phase 4 remains open until migration policy and cross-platform durability behavior are defined and verified.

## Phase 5 — Minimal diagnostics and CLI scenario

- [x] Show world status, tick, entity count, system result, event result, and save/load outcome.
- [ ] Review all failure messages for actionable recovery guidance.
- [x] Keep the CLI small; do not build a full launcher or editor.
- [x] Keep diagnostics limited to the sample world and its public status.

**Exit gate:** passed for the current sample scenario; error-message review remains open.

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
