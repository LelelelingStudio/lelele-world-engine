# Stage A Implementation Plan

> Status: proposed executable work plan. All tasks are planned until implemented and verified. This plan is deliberately ordered around one end-to-end vertical slice rather than twelve independently built Engines.

## 1. Goal

Deliver a small, headless, local 2D Core Runtime demonstration that can create a world, create and query entities/components, advance logical time, process a traceable event, save, reload, and pass automated tests.

Stage A is complete only when the acceptance checklist in [MVP Product Definition](MVP_PRODUCT_DEFINITION.md) is met. A demo that merely compiles is not completion.

## 2. Work phases

### Phase 0 — Repository and toolchain validation

- **A0.1** Run the Rust validation spike described in [Technical Baseline](TECHNICAL_BASELINE.md).
- **A0.2** Record exact toolchain, OS targets, dependency licenses, and build/test resource measurements.
- **A0.3** Create the Cargo workspace, formatting/lint configuration, and minimal CI workflow.
- **A0.4** Add contribution instructions for code, tests, and decision records.

Exit gate: clean checkout builds and tests on the reference Mac; CI runs formatting, lint, and tests on macOS/Linux.

### Phase 1 — Core skeleton and errors

- **A1.1** Create the initial workspace crates listed in [Repository Structure](REPOSITORY_STRUCTURE.md).
- **A1.2** Define typed IDs, version types, structured errors, and runtime status.
- **A1.3** Define the World API boundary and ownership rules.
- **A1.4** Add tests for invalid lifecycle transitions and failed initialization.

Exit gate: an empty world can be created, initialized, stopped, and independently instantiated.

### Phase 2 — Entity and component vertical slice

- **A2.1** Benchmark the selected ECS candidate against a small representative dataset.
- **A2.2** Implement LWE-owned stable EntityId allocation and validation.
- **A2.3** Implement component schema registration and version metadata.
- **A2.4** Implement validated attach/read/update/remove operations.
- **A2.5** Implement a simple sequential system/query pass.
- **A2.6** Test identity stability, invalid operations, and independent worlds.

Exit gate: the demo creates several entities, attaches components, queries matching entities, and updates state through Core-owned operations.

### Phase 3 — Time, events, and reproducible inputs

- **A3.1** Implement integer logical ticks and pause/resume semantics.
- **A3.2** Define event type/version and stable sequence allocation.
- **A3.3** Implement due-event ordering and bounded same-tick scheduling behavior.
- **A3.4** Add explicit seeded/versioned random streams for tests.
- **A3.5** Add deterministic scenario replay tests within the documented scope.

Exit gate: identical initial state and input sequence produce the same tested result under the supported deterministic profile.

### Phase 4 — Save/load and recovery

- **A4.1** Define the versioned save envelope and schema validation.
- **A4.2** Export a coherent committed world snapshot.
- **A4.3** Implement save-to-temp, flush, validate, and atomic replacement where supported.
- **A4.4** Implement load-to-temporary-world, validate, then activate.
- **A4.5** Preserve previous known-good saves and test interrupted/corrupt writes.
- **A4.6** Add format-version mismatch and unknown-data handling tests.

Exit gate: create → mutate → save → close → load → continue passes; failed save/load never destroys the last known-good source.

### Phase 5 — Built-in module baseline

- **A5.1** Define module descriptors and Core API compatibility metadata.
- **A5.2** Validate required/optional dependencies.
- **A5.3** Detect missing, incompatible, and cyclic dependencies.
- **A5.4** Test registration/initialization failures and clean rollback.

Exit gate: valid built-in modules register; invalid graphs fail with actionable diagnostics. No dynamic code loading is required.

### Phase 6 — Diagnostics and developer harness

- **A6.1** Add structured errors and logs with correlation IDs.
- **A6.2** Expose world status, tick, entity counts, event status, and save status.
- **A6.3** Add a minimal CLI demonstration path.
- **A6.4** Ensure diagnostic export redacts private paths and sensitive values.

Exit gate: a developer unfamiliar with internal code can run the example and understand success/failure without opening a debugger.

### Phase 7 — Hardening and performance baseline

- **A7.1** Add integration tests for the full world lifecycle.
- **A7.2** Add failure-path tests for event handling, save/load, and module validation.
- **A7.3** Benchmark entity iteration, component query, event processing, and save/load.
- **A7.4** Record CPU, memory, duration, and storage I/O with reproducible metadata.
- **A7.5** Run a bounded long-duration stability test.
- **A7.6** Fix correctness and resource-bound issues before adding features.

Exit gate: Stage A acceptance checklist passes; no unreviewed performance claims.

## 3. Required end-to-end demo

The first useful executable scenario should be intentionally small:

1. Create a world with a fixed test seed.
2. Register a minimal set of component schemas.
3. Create a few entities with stable IDs.
4. Attach and update components through the Core API.
5. Advance logical time by a known number of ticks.
6. Process one scheduled event and record its result.
7. Save the world and close it.
8. Load the save into a fresh world instance.
9. Verify world identity, entity IDs, component values, tick, event sequence, and next-ID allocator.
10. Advance again and verify the expected result.

This scenario is the first vertical slice. A city simulation, renderer, launcher, or plugin marketplace is not needed to prove it.

## 4. Task order and critical path

`Rust spike → workspace/CI → world lifecycle → entity/components → time/events → save/load → module validation → diagnostics → hardening`

Save/load design begins early, but full persistence implementation follows stable data contracts. Entity IDs, event ordering, and schema versions must be defined before save compatibility tests can be meaningful.

## 5. Definition of Done for every task

A task is done only when:
- Its behavior and ownership boundary are documented.
- Normal and relevant failure paths have automated tests.
- Errors are actionable and do not claim uncommitted changes succeeded.
- No authoritative data is silently discarded.
- Formatting, lint, and test checks pass.
- Resource behavior is bounded or explicitly measured.
- Documentation accurately labels implemented versus planned behavior.

## 6. Explicitly deferred during Stage A

Do not block the first vertical slice on:
- 3D runtime/rendering, terrain, physics, or spatial streaming.
- Full city, society, economy, politics, or NPC AI.
- Distributed workers/storage, multiplayer, or host migration.
- Third-party dynamic plugins or a public module marketplace.
- Full LPO optimization; only basic measurements and safe fixed limits are needed.
- A custom allocator, database, programming language, or large AI model.
- Full editor, launcher, asset marketplace, or cloud service.
- Cross-platform bit-identical floating-point simulation.

## 7. Review checkpoints

Review architecture only at explicit gates:
- After the Rust/ECS spike.
- After the first world/entity/time/event vertical slice.
- After save/load failure testing.
- Before declaring Stage A complete.

Do not repeatedly redesign the whole architecture in response to a local implementation detail. Record the evidence, update the relevant contract, and keep the vertical slice moving.
