# Core Data Contracts for Stage A

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

> Status: proposed behavioral contract for the first implementation. Exact Rust types and method signatures will be written alongside tested code; this document defines semantics, not a frozen public API.

## 1. World identity and lifecycle

A world has a stable `WorldId`, configuration, logical clock, entity allocator, event sequence, registered systems/modules, and authoritative state.

Initial lifecycle:

`Created → Initialized → Running ↔ Paused → Stopped`

- A world must not advance while paused or stopped.
- Two world instances must not share mutable authoritative state accidentally.
- A failed initialization must not leave a partially active world.
- Stopping a world must finish or safely cancel pending work before its state is exported.
- Reopening a save creates a validated world instance; it does not silently merge into another world.

## 2. Entity identity

- `EntityId` is an LWE-owned stable identifier, not an ECS library's internal handle.
- Stage A uses a monotonically increasing unsigned 64-bit ID within a world.
- IDs are never silently reused. Deletion/tombstoning does not rewind the allocator.
- The save stores the next available ID and validates it against all persisted IDs.
- Entity IDs are scoped by `WorldId`; cross-world references must include world identity or an explicit mapping.
- Storage handles may change after load/compaction without changing `EntityId`.

If a 64-bit exhaustion policy is ever reached, creation must fail safely; wraparound is forbidden.

## 3. Components and systems

- Component schemas have stable names/IDs and explicit schema versions.
- A component is attached to an entity through a validated Core operation.
- Component ownership and mutation rules are explicit; no arbitrary mutable references escape the world boundary.
- Systems declare the component data they read and write.
- Stage A may use a simple sequential system schedule. Parallel scheduling is not implied.
- Query iteration order is not a determinism guarantee unless explicitly specified.
- Schema changes require migration or a safe incompatibility error.

## 4. Logical time

- World time is an integer tick counter.
- A tick has a configured logical duration; wall-clock time is only an input to an optional host loop, not the authoritative simulation clock.
- Pausing stops tick advancement.
- Advancing by N ticks must have documented overflow and cancellation behavior.
- Calendar/date presentation is a separate mapping from logical ticks and is not required in the first vertical slice.
- Time comparisons and event ordering must not depend on floating-point seconds.

## 5. Events

An event record includes:
- Stable event type identifier and schema version.
- World identity.
- Logical tick.
- Monotonic sequence number.
- Optional source entity/module identity.
- Validated payload.
- Processing status/result for traceable events.

For the first scheduler, due events are processed in a stable order: logical tick, then explicit priority, then sequence number. Events scheduled during processing follow a documented rule and cannot create an unbounded same-tick loop. Failed events produce diagnostics and do not falsely report a committed world change.

## 6. Commands and ownership

- Read operations are queries and must not mutate authoritative state.
- State changes enter through commands or validated system operations.
- The owning subsystem validates preconditions and commits the change.
- A successful response means the authoritative change was committed, not merely queued.
- Important commands have stable IDs or idempotency keys where retries are possible.
- Events report committed facts; event subscribers do not gain permission to mutate another subsystem's private state.

Stage A can keep these interfaces in-process and synchronous.

## 7. Randomness and reproducibility

- No authoritative simulation system may use an untracked global random generator.
- Each scenario/world uses an explicit master seed and named/versioned random streams.
- Stream derivation must be stable and documented.
- Changing the algorithm or stream derivation requires a determinism-contract version change.
- Tests record seed, initial state, inputs, core version, and configuration.
- Random floating-point distributions are avoided in authoritative decisions until cross-platform semantics are specified.

## 8. Save snapshot and recovery

- Saving operates on a coherent committed snapshot, not a partially updated live world.
- Snapshot creation must not expose half-committed transactions.
- The active save remains intact until the replacement has been written and validated.
- Load parses into a temporary candidate world, validates it, then makes it active.
- Migration operates on a copy or recoverable staging file; the source remains available until success.
- Unknown or unsupported data is never silently dropped.
- Integrity checks detect truncated, malformed, or mismatched data and return actionable errors.

## 9. Module baseline

Stage A module support means:
- Built-in module descriptors with stable IDs and versions.
- Required/optional dependency declarations.
- Dependency graph validation and cycle rejection.
- Compatibility checks against a small Core API version.
- Clear registration and initialization errors.

It does not mean dynamic library loading, arbitrary third-party code execution, package installation, a marketplace, or a complete sandbox. Those require separate threat modeling and versioned contracts.

## 10. Diagnostics

Every important failure should include:
- Stable error category/code.
- Operation and relevant world/module/entity IDs where safe.
- Whether state was committed.
- Whether source data remains intact.
- A safe next action.
- A trace/correlation ID when available.

Diagnostics must not expose credentials or unrelated private world content. Performance metrics are observations, not correctness guarantees.
