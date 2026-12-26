# Decisions and Open Questions

> **Decision authority:** this file contains a mixture of earlier preferences and proposals. A row does not mean a feature is implemented or approved for the current milestone. [Project Principles](PROJECT_PRINCIPLES.md), [MVP Product Definition](MVP_PRODUCT_DEFINITION.md), and [Roadmap](ROADMAP.md) govern current priority. When an older long-term preference conflicts with the current small-scope policy, defer it and require a fresh evidence-based decision.

This file distinguishes confirmed project direction from proposals and unresolved implementation choices. A design name does not imply that a subsystem has already been implemented.

## Confirmed project direction

| Topic | Current direction |
|---|---|
| Project identity | Lelele World Engine / LWE; a modular world-simulation core |
| Development sequence | Start with 2D core development and a 2D Earth simulation; develop 3D core capabilities afterward |
| Long-term core family | Independent 2D Core and 3D Core build/runtime targets |
| Core relationship | Share common libraries and standards where useful; do not forcibly bundle the two runtimes |
| Game development | 2D and 3D games are separate development targets after the core foundation matures |
| 3D-to-2D compatibility | Use declared downgrade rules and derived runtime views; do not silently destroy original 3D save data |
| 2D-to-3D conversion | Provide Save Dimension Expansion (SDE) with game-defined spatial expansion rules |
| SDE safety | Preserve original save; use copy/branch, validation, preview, backup, and rollback |
| Shared systems | Dimension-independent life, society, economy, events, time, AI interfaces, and module standards should be reusable |
| Architecture | Three levels: core runtime, optional domain systems, feature modules |
| Runtime layering | Platform adaptation → core runtime → shared simulation services → optional domain systems → game/application; presentation remains a separate consumer |
| Module communication | Use public queries/service interfaces, validated commands/transactions, and versioned events/subscriptions |
| Data ownership | Each authoritative domain has an owning system; modules do not directly mutate another module's private data |
| Module environment | LME coordinates runtime registration, dependency validation, activation, capabilities, lifecycle, and diagnostics |
| Module dependencies | Default dependency graph is acyclic; dependencies and conflicts are declared and validated |
| Module upgrades | Independent upgrades are allowed when API, dependency, migration, and save compatibility checks pass; recoverable migration is required |
| Third-party core extensions | Allowed through documented extension points, with declared compatibility, dependencies, capabilities, and data ownership; mandatory core invariants cannot be silently redefined |
| World generation | Procedural generation must be coherent and constraint-validated, not arbitrary random selection |
| Seed management | Use a master world seed and independent versioned random streams for generation domains |
| Reproducibility | Requires seed, generator version, core/module versions, and configuration—not seed alone |
| Name generation | Generate names from linguistic rules and context, not only a fixed complete-name list |
| Shared AI | All LWE games should be able to reuse common intelligence infrastructure |
| Lightweight agents | Shared LNAI runtime processes many agents; do not create one OS process/model copy per NPC |
| Compact model | LWM-20 is a proposed optional ~20 MB target, not an implemented/validated model |
| AI authority | AI proposes actions; domain systems validate and LEI commits authoritative changes |
| AI fallback | Core simulation must function without loading an AI model |
| Society simulation | Shared LSSI umbrella for configurable economy, politics, organizations, social structures, institutions, and history |
| Adaptive fidelity | AMSA is a cross-system multi-scale simulation direction |
| Runtime modes | Design for Library and Standalone; implement Library first, Standalone later |
| Browser delivery | Browser execution is a target; local storage/offline caching are planned |
| Server requirement | No mandatory purchased or always-on owner-operated server for local play |
| Multiplayer | LAN multiplayer; host-authoritative simulation first |
| Client computation | Off by default; requires host-owner permission, admin delegation, and device-owner consent |
| Client caches | Client requests nearby environment data; host retains complete authoritative save |
| Chunk model | Uniform square base chunks with adaptive internal subdivision |
| Detail streaming | Progressive World Detail Streaming (PWDS) |
| Diagnostics | Original bilingual World Observatory |
| Commands | Bilingual World Command Center: command line plus graphical assistance |
| Presentation separation | Rendering, animation, audio, and UI are separate from authoritative simulation |
| 2D/3D presentation | Separate independently distributable presentation targets; do not force a 2D game to bundle 3D runtime |
| Graphics abstraction | LRI uses a unified Graphics Backend Interface (GBI), allowing multiple replaceable backends and future graphics APIs |
| Graphics backend selection | Detect capabilities, select a compatible backend, and provide fallback; actual API support matrix and implementation order remain open |
| Asset infrastructure | LARI manages stable asset identity, import, metadata, dependencies, runtime variants, caching, and loading |
| Asset authoring | External authoring tools are allowed; LWE does not require a proprietary editor |
| Asset preservation | Default to preserving editable source assets separately from optimized runtime artifacts; project owners may configure source retention |
| Asset quality | Support optional quality/LOD variants selected according to device and runtime capabilities |
| Asset updates | Support versioned, integrity-checked, incremental updates where the distribution source allows; installed assets remain usable offline |
| Resource distribution | LWE Hub may combine official directory, open community publishing, and external catalogs; official service is not a runtime dependency |
| Development automation | LDAI is an internal-only, local-first LWE development toolset, not part of game runtime and not currently a separate public project |
| LDAI first version | Deterministic generators, validators, tests, indexing, and safe rule-based edits; no language model required |
| LDAI future intelligence | Structured code intelligence and a self-trained small code model may be explored after verified project data and measurable use cases exist |
| LDAI permissions | Low-risk tasks may run automatically; core architecture, save-schema, security, permission, license, and destructive changes require human approval |
| Health and education | LHeSI and LEdSI are accepted optional Level 2 domain systems |
| Justice and public safety | LJSi and LPSecI are accepted optional Level 2 domain systems |
| Goals and tasks | LGOI is accepted as a general goal/task system for individuals and organizations |
| Distributor autonomy | Downstream product teams may control their own packaging, official catalogs, mod services, branding, and release channels within component license terms |
| Distribution management | LWEDM means LeleleWorldEngine Distribution Management; it is LWE-specific, not studio-wide |
| Languages | Simplified Chinese and English at minimum |
| Current license | Apache License 2.0 for the current repository and releases; future license changes require a separate decision and must respect existing grants and contributor rights |
| Brand presentation | A unified LWE startup animation is a long-term product/branding goal; Apache-2.0 does not make splash-screen display mandatory for downstream products |

## First MVP product definition

The first executable milestone is a local-first 2D Core Runtime. Stage A validates world lifecycle, stable entity identity, component registration/storage, controlled time advancement, traceable events, reproducible test inputs within a documented scope, save/load, basic module registration/dependency validation, diagnostics, automated tests, and resource measurements. Stage B uses a small fictional 2D city/district as a vertical slice to validate characters, households, work, relationships, simple routines, and world evolution.

This is a staged implementation scope, not a reduction of the long-term architecture. A 3D runtime, planet-scale simulation, every domain system, public marketplace, internet multiplayer, distributed workers/storage, mandatory AI model, and full editor are not prerequisites for the first MVP. See [MVP Product Definition](MVP_PRODUCT_DEFINITION.md) for acceptance criteria and release gates.

## Proposed system names

These names are current architecture labels and may be refined before implementation:

- ECS / Entity Relationship Graph (ERG)
- LEI — Lelele Event Infrastructure
- LTDS — Local Time Domain System
- LSI — Lelele Spatial Infrastructure
- LLSI — Lelele Life Simulation Infrastructure
- LIAI — Lelele Intelligence Infrastructure
- LNAI — Lelele Native Agent Intelligence
- LWM-20 — proposed compact model target
- LAMS — proposed adaptive memory system; detailed design pending
- LWGS — Lelele World Generation System
- WSS — World Seed System
- LNG — Lelele Name Generation System
- LSSI — Lelele Society Simulation Infrastructure
- LESI — Economic Simulation
- LPSI — Political Simulation
- LOI — Organization Infrastructure
- LCSI — Social Structure and Relationships
- LISI — Institutions and Rules
- LHSI — History and Social Change
- LRE — Lelele Rules Engine
- AMSA — Adaptive Multi-Scale Simulation Architecture
- PWDS — Progressive World Detail Streaming
- SDE — Save Dimension Expansion
- LHeSI — Lelele Health Infrastructure
- LEdSI — Lelele Education Infrastructure
- LJSi — Lelele Justice Infrastructure
- LPSecI — Lelele Public Safety Infrastructure
- LGOI — Lelele Goals & Objectives Infrastructure
- LNWI — Lelele Natural World Infrastructure
- LRI — Lelele Rendering Infrastructure
- GBI — Graphics Backend Interface
- LANI — Lelele Animation Infrastructure
- LASI — Lelele Audio System Infrastructure
- LARI — Lelele Asset Resource Infrastructure
- LME — Lelele Module Environment
- LDAI — Lelele Development Automation Infrastructure (internal toolset)
- LWEDM — LeleleWorldEngine Distribution Management

## Important technical clarifications

- Static hosting distributes files; it does not keep a simulation running after the browser closes.
- Browser storage can be quota-limited or cleared. Save export/import and backups are required.
- Client environment caches are not substitutes for the host's complete authoritative save.
- The 125% capacity concept means 100% expected workload plus 25% reserve headroom, not continuous 125% utilization.
- Network distance (latency) and world-space distance are separate scheduling factors.
- Client-computed results remain untrusted until host validation.
- Host migration must prevent split-brain operation. If unique authority cannot be established, pause safely.
- A 20 MB model file size does not guarantee broad language capability or low runtime memory; benchmarks are required.
- Same seed does not guarantee identical output across changed generator/module versions or nondeterministic external inputs.
- 2D compatibility cannot reproduce game mechanics that inherently require 3D simulation.
- Rendering/animation LOD and simulation fidelity are separate controls; lowering visual detail must not silently discard authoritative simulation state.
- LWEDM release-profile settings control one distributor's own products and services; they do not revoke rights granted by component licenses.
- A unified graphics interface does not imply identical capabilities or performance across all graphics APIs; supported backends must be evaluated and tested per target.
- Asset quality variants affect presentation only; unloading visual assets must not delete authoritative simulation data.
- LDAI automation is not a substitute for tests or human review. Model-generated code is untrusted until validated.

## Proposed Core Runtime engine design

The following design proposals are documented in [Core Runtime Engine Contracts and Infrastructure](CORE_RUNTIME_ENGINES.md). They are not implementation guarantees:

- **EIS — Engine Interface Standard:** shared descriptors, lifecycle semantics, dependency/resource contracts, observability, security, versioning, and conformance tests.
- **Memory Engine:** memory budgets, allocator interface, bounded pools/caches, pressure monitoring, object lifetime coordination, diagnostics, and safe recovery.
- **Data Engine:** entity/component infrastructure, query planning, multiple index strategies, change tracking, coherent snapshots, migration, validation, and integrity checks.
- **Execution Engine:** bounded worker pools, task graphs, priorities, concurrency controls, deterministic execution profiles, backpressure, cancellation, and checkpoints.
- **Communication Engine:** Query/Command/Event contracts, message routing, subscriptions, transaction coordination, idempotency, delivery, ordering, backpressure, and tracing.
- **LPO — Lelele Performance Optimization:** cross-engine constrained multi-objective resource optimization. First version is rules/statistics-based and does not require an AI model.

### Cross-engine design principles

- Resource optimization seeks a measured balance among throughput, responsiveness, stability, simulation quality, and resource consumption; it does not maximize one metric blindly.
- Data integrity, permissions, user requirements, and minimum simulation correctness are hard constraints.
- Budgets are bounded targets/limits, not eager reservations.
- Caches and indexes are rebuildable/evictable derived structures; authoritative world data is not disposable cache.
- Long-running work should expose honest progress, cancellation, and safe checkpoints where applicable.
- Queues, retries, concurrency, pools, and extension workloads must be bounded.
- Example diagrams, percentages, budgets, and subsystem counts in design discussions are illustrative until validated by prototypes and benchmarks.

## Stage A technical baseline (proposed)

The Stage A starting baseline is Rust on the stable toolchain with Cargo Workspace, a native local single-process runtime, headless operation, integer logical ticks, world-scoped monotonic 64-bit entity IDs, ordered versioned events, explicit seeded/versioned random streams, built-in module descriptors, and a versioned inspectable JSON save envelope for the first prototype. This baseline is recorded in [Technical Baseline](TECHNICAL_BASELINE.md) and remains subject to its validation gate.

The initial workspace should contain only a small number of crates: `lwe-core`, `lwe-storage`, `lwe-testkit`, and `lwe-cli`. Engine responsibilities remain logical modules until real implementation boundaries justify crate separation. See [Repository Structure](REPOSITORY_STRUCTURE.md).

Stage A uses a sequential deterministic simulation path; multi-thread deterministic execution, dynamic plugins, WASM sandboxing, networking, and browser builds are deferred. The Stage A runtime prototype now uses hecs 0.11.4 for typed component storage, with an LWE-owned schema registry, external entity IDs, snapshot adapter, and deterministic ordered query wrapper. This is a reversible implementation choice, not a stable API or permanent engine-wide commitment. The diagnostic benchmark ran on a GitHub-hosted x86-64 runner; target-device measurements remain outstanding. See [Core Data Contracts](CORE_DATA_CONTRACTS.md), [Stage A Implementation Plan](STAGE_A_IMPLEMENTATION_PLAN.md), and [Testing and Quality](TESTING_AND_QUALITY.md).

## Decision: use hecs for the current Stage A ECS prototype (2026-12-26)

**Status:** accepted for the current prototype; explicitly reversible.

- Use hecs 0.11.4 as the typed runtime component store instead of the first JSON/BTreeMap runtime prototype.
- Keep LWE-owned stable string schema IDs and positive schema versions in ComponentRegistry; Rust TypeId is an internal mapping, not a persisted identifier.
- Keep LWE-owned monotonic external EntityId values and map them to internal hecs entity handles. Do not expose hecs handles as the persisted public identity.
- Keep LWE-owned snapshot entries and serialize registered component values through type-specific adapters. Restoring a snapshot requires the matching typed ComponentRegistry.
- Provide a deterministic ordered typed query path for systems where iteration order affects simulation results. Use direct per-entity owned reads only for occasional/random access, not hot loops.
- Do not adopt Bevy ECS's scheduler at this stage. LWE needs a small sequential, deterministic scheduler first; scheduling policy remains an LWE responsibility.
- The diagnostic workload showed a large improvement over the initial JSON/BTreeMap prototype, but the test was a single synthetic run on a hosted x86-64 runner. It is not a general performance claim and does not replace Apple Silicon target-device measurements.

**Revisit when:** a broader simulation workload, target-device measurements, save/load migration tests, or module integration reveal a concrete limitation in hecs or the current adapter.

## Decision: keep Stage A system execution sequential and deterministic (2026-12-26)

**Status:** accepted for Stage A.

- Systems execute sequentially by ascending explicit order, then registration sequence.
- Typed component query iteration uses ascending LWE external EntityId where deterministic order is required.
- Systems declare read/write schema IDs. The scheduler validates those IDs against the world's ComponentRegistry and passes a restricted SystemContext to each closure. The context enforces declarations for its exposed component read, update, query, and iteration methods; future context methods must preserve this boundary.
- The first system error stops the remaining schedule and reports systems that completed successfully. Changes from completed systems are not rolled back.
- Parallel execution, conflict-based batching, rollback, and automatic retries are out of scope until a concrete workload and failure model justify them.
- Logical tick advancement and due-event processing will be integrated in the next Stage A phase; the current CLI demonstration invokes the schedule explicitly.

## Decision: define bounded, at-most-once event processing for Stage A (2026-12-26)

**Status:** accepted for Stage A.

- Persist event type ID, schema version, target tick, priority, sequence, and JSON payload in the World snapshot.
- Order due events by ascending target tick, descending priority, then ascending sequence.
- Process due events one logical tick at a time through advance_with_events, with a caller-supplied maximum number of events per tick.
- Events created by a handler for the current tick may run in the same tick, subject to the same budget.
- Unknown handlers and schema-version mismatches leave the event queued and stop the current processing call.
- A handler failure consumes the event, stops processing, and returns an error. Stage A does not retry or roll back handler side effects.
- Budget exhaustion leaves unprocessed due events queued. Pending events can be cancelled before processing.
- Event handler registrations are application-owned and are not serialized. The application must register compatible handlers after loading a world.
- The plain advance method changes the clock only; applications that need event processing must use advance_with_events or process_due explicitly.

## Decision: use a unified deterministic tick phase order (2026-12-26)

**Status:** accepted for Stage A.

- Each World::step increments the logical tick first.
- Due events for the new tick are processed second, in their deterministic queue order and within the configured event budget.
- The sequential SystemSchedule runs third, ordered by explicit order then registration sequence.
- Systems therefore observe mutations made by events due on the same tick.
- If event processing fails, systems for that tick do not run. If a system fails, the tick and any already processed event effects remain applied; no automatic rollback is performed.
- World::advance remains a clock-only primitive. Applications that want the complete simulation phase order should use step or run_ticks.

## Open implementation decisions

1. Final Rust toolchain/MSRV and dependency set after the validation spike.
2. Whether a future license change is justified for new releases; the current repository and releases remain Apache-2.0.
3. Exact time/calendar model, tick semantics, and deterministic replay requirements.
4. Whether to keep or replace the current hecs 0.11.4 runtime prototype after target-device measurements and broader workload tests.
5. Module manifest, package format, dependency resolver, and sandbox.
6. Final save payload representation, schema migration policy, and platform-specific atomic replacement details after the first JSON prototype.
7. Browser build strategy and WebAssembly scope.
8. Native packaging and cross-platform distribution.
9. Chunk dimensions, coordinate conventions, serialization, compression, and LOD algorithms.
10. Network protocol, peer authentication, encryption, NAT traversal, and internet multiplayer.
11. Host migration fencing/consensus implementation and recovery guarantees.
12. Client computation verification, fault tolerance, and reserve-capacity measurement.
13. Exact 2D/3D shared-library boundaries and dimension compatibility profiles.
14. SDE conversion schemas, preview UX, and game-specific conversion rules.
15. LWM-20 architecture, training data, training approach, license, inference runtime, quality, and device benchmarks.
16. LNAI scheduling, agent memory representation, and performance limits.
17. WSS seed derivation algorithm and cross-platform reproducibility guarantees.
18. LNG linguistic rule formats, quality evaluation, and collision strategy.
19. AMSA aggregation/reconciliation algorithms and acceptable simulation fidelity.
20. Permissions/capabilities for third-party modules and administration.
21. Integration method for a future Lelele game engine.
22. Concrete GBI support matrix, API versions, backend implementations, and fallback order.
23. Animation data format, runtime, and synchronization contracts.
24. Audio backend, streaming, and codec policy.
25. UI toolkit, input abstraction, and accessibility implementation.
26. LWEDM permission bits, account model, release manifests, and service integration.
27. Component-by-component license compatibility and distribution compliance.
28. LARI importer support matrix, asset package format, and content cache implementation.
29. LDAI implementation language, command interface, safe workspace model, and task schema.
30. If justified later, LWE-specific code-model architecture, training corpus, training hardware, and evaluation benchmarks.

## License note

The current repository is licensed under the **Apache License, Version 2.0**. It permits commercial use, modification, and distribution, including closed-source downstream applications, subject to its terms. The repository includes the canonical license text in `LICENSE` and project attribution information in `NOTICE`.

Apache-2.0 requires preservation of applicable notices, but it does not require downstream games or applications to show an LWE splash screen or startup animation. The startup animation remains a product and branding goal, not a condition imposed by the current license.

A future release may be considered under a different license (including AAL or a purpose-designed license), but this is not automatic. Existing Apache-2.0 releases remain available under the rights already granted. Any future relicensing must account for copyright ownership, third-party components, and contributor permissions. Contributions submitted for inclusion are governed by Apache-2.0 under its Section 5 unless a separate written agreement applies. The project should establish an explicit contributor/relicensing policy before accepting substantial outside contributions if future relicensing is important.

Third-party code keeps its original license. Any reused code must preserve notices and comply with its original terms.

## Decision process

When a major direction is confirmed:
1. Update the relevant design document.
2. Record the choice and rationale here.
3. Mark superseded choices rather than silently deleting important history.
4. Use review branches/PRs for substantial or high-risk changes. Small documentation updates may be committed directly to the default branch when appropriate.
