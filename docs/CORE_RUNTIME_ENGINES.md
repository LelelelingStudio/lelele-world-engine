# Core Runtime Engine Contracts and Infrastructure

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

> Status: design proposal, not implemented. This document consolidates current design work for foundational Core Runtime engines. Names and subsystem counts are logical architecture concepts; they do not imply separate processes, crates, or independently shipped binaries.

## 1. Purpose and scope

This document specifies the current design baseline for:
- Engine Interface Standard (EIS).
- Memory Engine.
- Data Engine.
- Execution Engine.
- Communication Engine.
- LPO — Lelele Performance Optimization, a cross-engine optimization coordinator.

Storage Engine is intentionally not specified here yet; it is the next design area.

## 2. Core design principles

1. One authoritative owner per data domain. Other systems read through public queries and request changes through validated commands/transactions.
2. Contracts before implementation. Define behavior and compatibility before choosing Rust traits, async boundaries, crate layout, or serialization.
3. Logical engines, not process boundaries. The first implementation is one local process with statically composed components unless evidence justifies otherwise.
4. Resource balance, not single-metric maximization. Optimize useful throughput, responsiveness, stability, simulation quality, and resource use under explicit constraints.
5. Correctness before performance. Never sacrifice authoritative data integrity, permissions, or required simulation invariants for speed.
6. Observable work. Long-running operations expose meaningful states, measurable progress, resource use, diagnostics, and safe cancellation/recovery.
7. Bounded behavior. Queues, caches, retries, concurrency, memory pools, and extension workloads need limits and backpressure.
8. Recoverable change. Migrations, bulk updates, saves, and multi-system operations need validation, checkpoints or backups, and failure policies.
9. Local-first and device-aware. The initial development reference includes an Apple Silicon Mac with 16 GB unified memory; this is not a universal minimum-device guarantee.
10. No false precision. Report exact percentages only when total work is measurable. Otherwise report stages, processed counts, or indeterminate progress.

## 3. Engine Interface Standard (EIS)

Every Core Engine and eligible runtime service should expose a common descriptor and lifecycle contract.

### 3.1 Engine descriptor

| Field | Purpose |
|---|---|
| engine_id | Stable, globally unique identifier |
| display_name | Human-readable name |
| engine_version | Implementation version |
| interface_version | Public contract version |
| manifest_schema_version | Descriptor format version |
| dependencies | Required, optional, and capability-based dependencies |
| provided_capabilities | Public services/capabilities offered |
| required_capabilities | Permissions/services needed |
| data_ownership | Authoritative data domains owned, if any |
| resource_profile | CPU, memory, I/O, GPU, and network expectations/limits |
| lifecycle_support | Supported lifecycle and recovery features |
| diagnostic_contract | Health, metrics, logs, and trace support |

The exact manifest encoding is open. The descriptor must be machine-readable, versioned, validated, and safe to inspect before activation.

### 3.2 Lifecycle contract

Proposed lifecycle:

Constructed → Configured → Validated → Initialized → Started → Ready

Shutdown path:

Ready/Started → Stopping → Stopped → Disposed

Requirements:
- Validate before acquiring expensive resources where practical.
- Initialization failure releases resources already acquired.
- Start failure must not leave the engine reported as ready.
- Stop prevents new work and applies a documented in-flight task policy.
- Shutdown releases runtime resources without deleting persisted data.
- Dispose releases instance-owned resources and references.
- Partially initialized engines expose diagnostics and a safe retry/recovery policy.
- These are lifecycle semantics, not a requirement for a separate public method for every state.

### 3.3 Public communication contract

Engine-to-engine communication uses:
- Query — bounded read; no authoritative mutation.
- Command — request for a state change, validated by the owning system.
- Event — notification of a validated fact or lifecycle change.

Public messages define identity, schema version, ownership, permissions, consistency expectations, error behavior, and delivery semantics.

### 3.4 Dependency, resource, and observability contracts

- Dependencies are declared and version-constrained; required and optional dependencies are distinct.
- Capability-based dependencies are preferred where they reduce coupling.
- The default dependency graph is acyclic; cycles are rejected with actionable diagnostics.
- Each engine declares expected/max resource use, adjustable parameters, workload classes, priorities, reclamation policy, and minimum resources required for correctness.
- Budgets are limits/targets, not eager reservations.
- Every engine exposes lifecycle/readiness, health, dependency health, resource metrics, structured logs, trace IDs, diagnostics, and required capabilities.
- Diagnostic exports filter sensitive data.

### 3.5 Versioning and conformance

Keep implementation version, public interface version, manifest schema version, and persisted data schema version distinct. SemVer is a candidate for public API evolution, but the exact compatibility policy remains open.

Shared contract tests cover descriptor validation, lifecycle cleanup, dependency resolution, permission enforcement, message semantics, resource limits, backpressure, diagnostics, and migration behavior where applicable.

## 4. LPO — Lelele Performance Optimization

LPO is a cross-engine optimization coordinator, not an authority over domain data and not a replacement for local resource managers.

### 4.1 Objectives

Balance useful throughput, responsiveness/latency, stability and recovery headroom, simulation fidelity, and CPU, memory, storage I/O, GPU, network, and power use where measurable.

Use constrained multi-objective optimization rather than maximizing one metric. Data integrity, permissions, user-selected requirements, and minimum simulation correctness are hard constraints.

### 4.2 Inputs and outputs

Engines publish metrics, workload pressure, safe adjustable controls, and hard limits. LPO may recommend or apply bounded changes through explicit interfaces, such as worker/concurrency limits, background task budgets, cache targets, prefetch limits, optional presentation quality, batch sizes, and update frequencies.

LPO must not directly mutate another engine's private state.

### 4.3 Control safety

- Every adjustable parameter has bounds.
- Apply rate limits and hysteresis to avoid oscillation.
- Support rollback to a known-safe profile.
- Record why a change was made and its measured outcome.
- Respect user overrides and explicit quality requirements.
- Reduce disposable work before reducing authoritative simulation correctness.
- First version uses rules and measured statistics; no AI model is required.

Potential user-facing profiles: Automatic, Low Resource, Balanced, High Performance, and Custom. These are policy presets, not promises of fixed RAM use or frame rate.

## 5. Memory Engine

### 5.1 Responsibilities and logical components

Memory Engine manages runtime allocation policy, pools, caches, pressure observation, object lifetime coordination, diagnostics, and safe memory-pressure response. It does not own persisted world data.

Logical components:
1. Memory Management Coordinator.
2. Memory Budget Manager.
3. Allocator Interface.
4. Memory Pool Manager.
5. Cache Manager.
6. Memory Pressure Monitor.
7. Object Lifetime Manager.
8. Memory Diagnostics.
9. Memory Recovery.

These do not need to be separate crates.

### 5.2 Policies

- Start with the platform/system allocator; benchmark before writing a custom allocator.
- Budgets are dynamic limits/targets and are not eagerly reserved.
- Pools have caps, reuse rules, and diagnostics.
- Cache entries have identity, size, priority, age/access metadata, and eviction policy.
- Cache eviction and unloading from RAM are not deletion of authoritative world data.
- Object release respects ownership, references, and in-flight work.
- Monitor process memory, allocation failures, growth rate, cache use, and OS memory pressure.
- Under pressure: stop optional prefetch; evict eligible caches; reduce disposable presentation resources; defer noncritical work; reduce optional concurrency; then safely pause or warn if necessary.
- Never silently delete characters, buildings, relationships, event history, or other authoritative state to reclaim RAM.

On Apple Silicon, CPU and GPU share unified physical memory. Their accounting must not be treated as independent physical pools. Platform memory-pressure signals should inform policy.

## 6. Data Engine

### 6.1 Responsibilities and logical components

Data Engine manages entity identity, component registration/storage, data access, query planning/execution, schemas, indexing, change tracking, validation, and snapshots. It does not decide domain behavior or take ownership away from ERG, LSI, LEI, or domain systems.

Logical components:
1. Data Management Coordinator.
2. Entity Manager.
3. Component Registry.
4. Component Storage.
5. Query Engine.
6. Data Access Layer.
7. Schema Registry.
8. Change Tracking.
9. Index Manager.
10. Data Validation.
11. Snapshot Manager.
12. Data Migration.
13. Data Integrity.

Query Planner/Optimizer, Index Lifecycle Manager, Incremental Indexing, Query Cancellation, Pagination, Query Cache, Query Explain, Progress Reporting, and Checkpoint support may live inside these components rather than becoming separate engines.

### 6.2 Entity and component rules

- Entity IDs are stable and never reused within a world.
- Entity identity is separate from component data and behavior.
- Components are typed/versioned data; systems process compatible component sets.
- Death, destruction, or deregistration changes lifecycle state and does not automatically erase history.
- Importing entities between worlds requires explicit identity mapping.
- Relationships and spatial placement remain separately owned by ERG and LSI.

### 6.3 Index and query strategy

No single index structure fits every workload. Select and combine indexes according to data shape and query pattern.

Candidate structures:
- Inverted indexes for text/token search.
- B+ tree or another ordered index for numeric/time ranges.
- Trie/prefix indexes for prefix lookup.
- R-tree or suitable spatial structures for geometric range queries.
- Hash indexes for exact-key lookup.
- Relationship-specific adjacency indexes for graph traversal.

A query planner may combine candidate sets, choose a selective execution order, and perform final predicate verification. Indexes are derived/auxiliary data: they must be rebuildable and must not become the sole authoritative copy.

Supported query families should include exact lookup, prefix/text search, numeric/time range, spatial range/radius/nearest-neighbor, relationship traversal, and multi-condition queries.

### 6.4 Search progress and explainability

Search APIs may report query phase, candidates examined, results found, indexes used, spatial cells/chunks covered, and a total-work estimate only when defensible.

Spatial UI may visualize completed, active, and unvisited areas. It must distinguish spatial coverage from candidate records examined and total query completion. Fast indexed lookups may complete without a progress animation; do not fabricate percentages.

Query Explain should expose the plan and actual execution stages to developers, including index selection, filtering, candidate counts, and timing.

### 6.5 Change tracking and versioning

Keep separate concepts:
- Data revision/version — revision of a record, chunk, or data partition.
- Change history/log — what changed, by whom/which system, and under which transaction.
- Task progress — how far a bulk operation has progressed.

A dirty-state marker can identify data needing save, re-indexing, or recomputation. A version number alone is not a full change log.

Bulk operations should support bounded batches, progress reporting, cancellation, and checkpoints where safe. Resume must validate that source revision and operation version still match.

### 6.6 Snapshot, migration, integrity, and residency

- Snapshots represent a coherent committed state, not a mixture of concurrent revisions.
- Snapshot implementation should minimize blocking and define its consistency boundary.
- Schema migration is versioned, previewable where practical, backed up, validated, and recoverable.
- Unknown fields/data must not be silently discarded.
- Integrity checks cover duplicate IDs, invalid references, schema violations, stale indexes, and inconsistent derived data.
- The owning domain validates and repairs its authoritative invariants; Data Engine reports issues and coordinates approved repair operations.

Potential data residency states:
- Resident — actively held in memory.
- Cached — loaded and reclaimable.
- Deferred — not currently loaded; fetched on demand.
- Archived — retained for historical lookup/recovery.

These are residency states, not importance rankings or permission to delete data. Simulation fidelity is controlled by simulation systems such as AMSA, not by Data Engine alone.

## 7. Execution Engine

### 7.1 Responsibilities and logical components

Execution Engine runs bounded tasks submitted by Core and authorized systems. It manages scheduling, workers, dependencies, priorities, concurrency, execution budgets, cancellation, checkpoints, and observability. It does not decide world time, domain validity, or event authority.

Logical components:
1. Execution Coordinator.
2. Task Scheduler.
3. Worker Pool Manager.
4. Task Dependency Manager.
5. Priority Manager.
6. Load Balancer.
7. Execution Budget Manager.
8. Concurrency Controller.
9. Deterministic Execution Coordinator.
10. Task Lifecycle Manager.
11. Execution Monitor.
12. Cancellation Manager.
13. Checkpoint Coordinator.

### 7.2 Task contract and lifecycle

A task should declare stable task ID, owner/module, workload class, priority, dependencies, resource estimate/limits, cancellation behavior, retry policy, determinism requirements, progress model, and checkpoint/resume support.

Proposed states:
Created → Validated → Waiting → Ready → Running → Completed

Exceptional states include Cancelled and Failed; Suspended and Checkpointed describe resumable states. Checkpointed is not necessarily terminal.

Progress may be expressed as completed units, stages, or an estimated fraction. Unknown total work remains indeterminate rather than reporting fabricated precision.

### 7.3 Dependency graph and workers

Use a directed acyclic task graph by default:
- Nodes are tasks; edges are prerequisites.
- Independent tasks may run concurrently.
- Cycles are detected and rejected with diagnostics.
- Dependency failure propagates according to explicit policies.
- A task cannot execute before required dependencies are satisfied.

Begin with a bounded local worker pool. Separate CPU-bound and I/O-bound workload policies. Support configurable worker limits and safe shutdown. Work stealing may improve utilization for suitable independent tasks. Do not create an OS thread per task or allow modules to create unbounded workers. Do not assume maximum CPU utilization is always optimal.

Prevent starvation through aging or bounded priority promotion without bypassing correctness-critical work. Potential priority classes are emergency/recovery, interactive, core simulation, ordinary background, and deferrable maintenance. Exact scheduling policy requires benchmarks.

### 7.4 Determinism

Support Normal, Deterministic, and Strict Deterministic execution profiles as design targets.

Reproducibility requires more than a seed:
- Stable task identities and defined conflict ordering.
- Versioned independent random streams.
- Explicit transaction commit ordering.
- Controlled external inputs and logical time.
- Defined floating-point and platform compatibility expectations.
- Replayable task inputs/results where appropriate.

Strict determinism may reduce throughput. Cross-platform bit-identical floating-point results must not be promised until proven.

### 7.5 Safety, flow control, and metrics

Include backpressure when producers outrun consumers, deadlock detection/diagnostics for supported wait graphs, bounded retries with error classification, task isolation, per-module execution quotas, queue limits, cooperative cancellation, and safe checkpoint/resume with input/version validation.

Publish queue depth, wait time, execution time, worker utilization, throughput, failure/retry rate, cancellation latency, and resource use. LPO may adjust safe concurrency and background budgets within declared bounds.

## 8. Communication Engine

### 8.1 Responsibilities and logical components

Communication Engine routes queries, dispatches commands, publishes validated events, manages subscriptions and queues, coordinates cross-domain transactions, and enforces message contracts. It does not own authoritative domain data or replace LEI's world-event lifecycle and causal-history responsibilities.

Logical components:
1. Communication Coordinator.
2. Query Router.
3. Command Dispatcher.
4. Event Bus.
5. Transaction Coordinator.
6. Subscription Manager.
7. Message Validation.
8. Message Queue Manager.
9. Message Ordering.
10. Idempotency Manager.
11. Schema Compatibility.
12. Capability Checker.
13. Delivery Manager.
14. Backpressure Controller.
15. Communication Diagnostics.

### 8.2 Query, command, and event rules

- Queries are bounded reads with explicit scope, consistency, cost, timeout, and cancellation semantics.
- Commands express intent; the authoritative owner validates preconditions, permissions, and domain rules before commit.
- Events announce validated facts. Consumers may update derived state or schedule work but may not use an event as permission to mutate another owner's data.
- Events and commands are versioned contracts.
- Presentation and AI submit intent through these contracts rather than directly changing authoritative state.

### 8.3 Cross-domain transactions

Use a short coordinated transaction for changes that must commit atomically within a bounded local transaction boundary. Use a Saga-style workflow for long-running processes spanning waits or independent steps.

- Every transaction has a stable ID and explicit participants.
- Each owner validates its own invariants.
- Commit/abort semantics and failure handling are defined before execution.
- Publish committed events only after the relevant commit boundary.
- Long-running workflows use explicit compensating actions; compensation does not erase history or pretend time was reversed.
- Do not promise distributed ACID transactions for the first single-process implementation.

### 8.4 Delivery, ordering, and idempotency

Messages should carry stable message ID, sender/owner, target/route, schema version, logical/creation time as appropriate, correlation/trace ID, transaction ID when relevant, and idempotency key for mutating commands.

Support explicit delivery/ordering policies:
- Unordered where order is irrelevant.
- Ordered within a defined key/partition.
- Causal ordering where dependencies require it.

Use bounded retries, deduplication, expiry policies, and dead-letter isolation. At-least-once delivery plus idempotent consumers is a practical baseline. Do not claim universal exactly-once delivery.

### 8.5 Subscriptions, permissions, backpressure, and diagnostics

- Subscriptions declare event types, filters, capabilities, quotas, and lifecycle.
- Disabling or revoking a module removes runtime delivery and subscriptions.
- Re-enabling requires fresh compatibility and permission validation.
- Persisted world data owned by the module is not deleted by disabling it.
- Third-party modules receive least-privilege access and bounded message quotas.
- Monitor queue depth, oldest-message age, delivery latency, retries, failures, consumer lag, and per-module rates.
- Apply bounded queues, producer throttling, and coalescing only for explicitly coalescible message types. Critical committed facts must not be silently dropped.
- Message Trace correlates a message across sender, router, receiver, transaction, retries, and final outcome. Diagnostics must not expose secrets or unauthorized world data.

## 9. Cross-engine ownership and boundaries

| Concern | Primary owner |
|---|---|
| World lifecycle and core boot | Core Control / Runtime |
| Task execution | Execution Engine |
| Memory allocation and pressure | Memory Engine |
| Entity/component structures and query infrastructure | Data Engine |
| Domain facts and invariants | Owning domain system |
| Non-spatial relationships | ERG / relationship service |
| Spatial data and spatial queries | LSI |
| World-event lifecycle and causal history | LEI |
| World time and local time domains | LTDS |
| Message routing and delivery | Communication Engine |
| Runtime module registration and lifecycle | LME |
| Package acquisition and package dependency resolution | LPM |
| Persistent save/load and recovery format | Storage Engine (specification pending) |
| Cross-engine resource optimization | LPO |
| Logs, metrics, traces, diagnostics | Diagnostic Engine, with engine-local instrumentation |

## 10. Initial implementation constraints

The first implementation should remain deliberately small:
- One local process and one World Instance at first.
- Static composition of logical engines; no requirement for dynamic engine plugins.
- Bounded worker pool and bounded queues.
- Mature system allocator first.
- Basic indexes only where measured query workloads justify them.
- Reliable save/load before advanced incremental persistence.
- Rule/statistics-based LPO.
- Contract tests and benchmarks before aggressive optimization.
- No distributed task execution or distributed transaction system in the minimum Core.

## 11. Open questions

The following remain unresolved until prototypes and benchmarks provide evidence:
- Concrete Rust crate/module boundaries and public trait design.
- Async execution model and cancellation semantics.
- Engine descriptor encoding and exact API versioning policy.
- ECS storage layout and index selection thresholds.
- Snapshot consistency implementation and storage format.
- Transaction implementation and exact cross-domain atomicity boundary.
- Deterministic replay scope and cross-platform numeric guarantees.
- Memory budget defaults and adaptive control algorithms.
- Which progress metrics can be estimated reliably.
- Benchmark workloads and performance acceptance thresholds.

## 12. Status discipline

Every capability described here is a design proposal unless explicitly marked implemented in a later implementation record. Do not present subsystem counts, example dashboards, target budgets, or candidate algorithms as measured product capabilities.
