# Architecture

> **Status:** conceptual map. Logical layers and composition levels do not require separate crates, processes, or independently shipped engines. The current implementation is only the small workspace described in [Stage A Runtime Status](STAGE_A_RUNTIME_STATUS.md). Prefer the simplest architecture that satisfies a tested use case.

## 1. High-level structure

LWE is organized into three levels:

1. **Core runtime (Level 1)** — mandatory foundational services shared by games.
2. **Optional domain systems (Level 2)** — reusable groups of simulation capabilities selected by each game.
3. **Feature modules (Level 3)** — smaller, independently reusable capabilities.

A game assembles the systems and modules it needs and supplies its own rules, content, and initial world data.

This is the **composition view**: it describes which capability groups a game selects. It is not the same as the runtime dependency view described in Section 15. The five runtime layers explain dependency direction; the three composition levels explain how a game is assembled. Presentation remains a separate consumer in both views.

The first implementation milestone is defined in [MVP Product Definition](MVP_PRODUCT_DEFINITION.md). The current first proving ground is a small fictional 2D city or district, used only after the minimum Core Runtime is runnable.

## 2. Core family: 2D first, independent 3D later

The development sequence starts with a 2D implementation and a 2D Earth/society simulation. This is a development strategy, not a permanent limit on LWE.

The long-term target is two independent runtime/build targets:
- **LWE 2D Core** — independently usable and distributable.
- **LWE 3D Core** — independently usable and distributable, developed after the simulation foundation is mature.

The two targets may share source libraries, data contracts, simulation systems, and standards. They must not be forcibly bundled into one runtime. A 2D game should not need to ship the 3D runtime.

The shared simulation foundation should be dimension-independent wherever possible. Spatial features that genuinely differ by dimension may have separate implementations behind compatible interfaces.

See [Core Family: 2D and 3D](CORE_FAMILY_2D_3D.md).

## 3. Core responsibilities

The core runtime is expected to provide:
- World and world-instance lifecycle.
- Entity identity and component/data contracts.
- Simulation scheduling and controlled time advancement.
- Event dispatch and traceable processing.
- Module discovery, dependency validation, activation, deactivation, and version compatibility.
- Persistence interfaces and save/load coordination.
- Logging, diagnostics, permissions, and runtime status.
- Extension points for game-specific systems.
- Interfaces for local, browser, and future networked execution.
- Seeded random-stream services for reproducible generation and simulation tasks.

## 4. Core runtime engine infrastructure

The Core Runtime is being decomposed into logical engines with shared contracts. The current design baseline covers the Engine Interface Standard (EIS), Memory Engine, Data Engine, Execution Engine, Communication Engine, and LPO (Lelele Performance Optimization). These are logical components, not a requirement for separate processes or crates. The first implementation is intended to remain local and in-process.

The design emphasizes single ownership of authoritative data, bounded resource use, observable work, recoverable changes, and constrained multi-objective optimization. Search, bulk updates, task execution, and communication should expose meaningful progress and diagnostics where measurable; they must not fabricate precision.

See [Core Runtime Engine Contracts and Infrastructure](CORE_RUNTIME_ENGINES.md) for the detailed proposal. Storage Engine design remains pending.

## 5. Simulation infrastructure

The current design includes the following foundational systems:

- **ECS / Entity foundation** — entity identity, components, systems, and relationship graph.
- **LEI** — event scheduling, causal relationships, transactional processing, and recovery.
- **LTDS** — local time domains with configurable rates and boundary behavior.
- **LSI** — spatial hierarchy, geography, chunks, queries, interiors, and streaming.
- **LLSI** — life and lifecycle simulation.
- **LIAI / LNAI** — shared intelligence infrastructure and lightweight agent runtime.
- **LSSI** — society simulation, coordinating economy, politics, organizations, social structure, institutions, and history.
- **LRE** — configurable, versioned rules execution.
- **AMSA** — cross-system adaptive multi-scale simulation fidelity.
- **LWGS / WSS / LNG** — procedural world generation, seed management, and linguistic name generation.

These are design-level boundaries. Detailed specifications and implementation sequencing are maintained in their dedicated documents.

## 6. Domain systems

The planned optional domain-system catalog includes:

- **LHeSI** — health states and healthcare services.
- **LEdSI** — education institutions, learning, assessment, and knowledge transmission.
- **LJSi** — legal institutions, case management, and justice workflows; legal rules use LRE.
- **LPSecI** — public safety, risk monitoring, emergency coordination, and recovery.
- **LGOI** — goals, objectives, plans, and tasks for people and organizations.
- **LNWI** — natural environment, hydrology, weather/climate, and natural hazards.
- **LBEI** — buildings, built environment, engineering, and urban development.
- **LTSI** — transportation and logistics.
- **LEnSI** — energy production, conversion, storage, distribution, and use.
- **LMfSI** — manufacturing and industrial production.
- **LAgSI** — agriculture and food production.
- **LSK / LExI** — scientific models and experimental workflows.

These systems are optional and selected according to each game's needs. Their appearance in this catalog does not make them universal dependencies. LPM validates the dependency graph for the selected package configuration.

See [Domain Systems](DOMAIN_SYSTEMS.md) for current responsibility boundaries.

## 7. Module system

Modules must support independent versioning, declared dependencies/conflicts, permissions, data migration, and safe activation/deactivation. Shared base modules may be extended by game-specific modules without forcing genre-specific behavior into the base.

See [Module System](MODULE_SYSTEM.md) and [Runtime and Module Architecture](RUNTIME_AND_MODULE_ARCHITECTURE.md).

## 8. Runtime modes

The same simulation logic should be reusable through multiple hosting modes:
- **Library mode**: simulation core runs inside the game process.
- **Standalone mode**: simulation core runs as a separate process and communicates through documented IPC/API.
- **Browser mode**: browser-compatible build, potentially using WebAssembly, with browser storage and browser lifecycle constraints.

The chosen direction is to design interfaces for both Library and Standalone modes, implement Library mode first, then add Standalone mode. Browser support is a planned delivery path; exact build technology remains open.

## 9. Game and world instances

- A game package may create multiple independent world instances.
- Each world has a unique world ID, its own time and simulation state, and its own save data.
- Multiple games may reuse the same core and shared modules, but runtime world state remains isolated.
- A save records core family/dimension, core and module versions, schema versions, and conversion history where applicable.

## 10. Dimension compatibility and save conversion

A 2D runtime may read supported 3D game data through a declared downgrade/compatibility profile. It must not silently delete source data; use a derived runtime view/copy and preserve unsupported data where feasible. Games that require essential 3D mechanics may be declared incompatible with 2D runtime.

A 3D runtime may host 2D games. **Save Dimension Expansion (SDE)** is the proposed conversion process for expanding a 2D save into a 3D-capable save. It maps coordinates and adds spatial data using game-defined rules while preserving stable entity IDs and dimension-independent state. SDE must work on a copy/new branch, provide validation, retain the original save, and support rollback.

## 11. World generation and intelligence

World generation uses a master seed with independent, versioned random streams for geography, climate, ecology, culture, names, population, history, and other domains. Reproducibility requires matching seed derivation, generator/core/module versions, and configuration; a seed alone is not a complete save.

LIAI provides shared intelligence interfaces. LNAI runs many agents through a shared runtime. The proposed LWM-20 compact model has an approximate 20 MB target and is optional; the core must work without it. Model outputs are action proposals, not direct authoritative state changes.

## 12. Simulation scale

The simulation supports different levels of detail:
- Player-nearby or critical area: detailed simulation.
- Distant areas in the same city: more abstract simulation.
- Other cities/regions: aggregate simulation.

AMSA coordinates fidelity changes. Important state and causal history must remain coherent when an area moves between detailed and aggregate simulation.

## 13. Presentation boundary

Authoritative simulation is separate from rendering, animation, audio, and UI. These presentation systems consume simulation state and submit user intent through documented commands/events; they do not directly own authoritative world state.

The planned presentation boundaries are:
- **LRI** — rendering infrastructure with a unified Graphics Backend Interface (GBI) for multiple replaceable graphics API backends.
- **LANI** — animation infrastructure.
- **LASI** — shared audio infrastructure.
- **LARI** — asset/resource infrastructure for import, metadata, runtime variants, caching, and loading.
- **UI/input contracts** — interface composition, input abstraction, localization, and accessibility.

The 2D and 3D presentation targets should be independently buildable and distributable. A 2D game must not be forced to ship a 3D renderer. Shared resource contracts and tools may be reused without bundling both runtimes.

See [Presentation Architecture](PRESENTATION_ARCHITECTURE.md) and [Asset and Resource Pipeline](ASSET_PIPELINE.md).

## 14. Diagnostics

### World Observatory
A bilingual status and diagnostics panel showing world ID, simulation time, region, character state, scheduler status, pending events, active modules, performance, and save status. It offers different information depths for ordinary players and developers. Visual design must be original.

### World Command Center
A bilingual command facility combining command line with graphical assistance, command discovery, autocomplete, and permission-aware operations. It supports querying, administration, debugging, and extension workflows.

## 15. Runtime composition and module coordination

LWE uses a logical dependency direction: platform adaptation → core runtime → shared simulation services → optional domain systems → game/application layer. Presentation is a separate consumer of simulation state.

**LME — Lelele Module Environment** is the planned runtime registry and lifecycle coordinator. It validates manifests, versions, dependencies, conflicts, capabilities, activation order, and module health. It does not replace the simulation scheduler or execute every module's work.

Modules communicate through three documented mechanisms:
- Queries/direct service interfaces for bounded reads and non-committing requests.
- Commands and transactions for requested state changes, validated by the owning domain.
- Versioned events/subscriptions for notifications of validated facts and lifecycle changes.

Each authoritative data domain has an owning system. Modules must not directly mutate another module's private data. The default dependency graph is acyclic. Module upgrades require compatibility checks and recoverable data migration; code rollback does not automatically reverse committed world history.

Third parties may create foundational capability extensions through public extension points (for example, orbital simulation), but must declare dependencies, permissions, data ownership, and compatibility. They may not silently redefine mandatory core invariants or bypass security boundaries.

See [Runtime and Module Architecture](RUNTIME_AND_MODULE_ARCHITECTURE.md) and the [Glossary](GLOSSARY.md) for terminology.

## 16. Internal development automation

**LDAI — Lelele Development Automation Infrastructure** is an internal, local-first toolset for LWE development. It is not part of released game runtimes and is not currently planned as a separate public project.

The first version prioritizes deterministic generators, manifest/dependency validation, test/build orchestration, source indexing, and safe rule-based edits. It does not require a language model. A structured code-intelligence layer and a self-trained small code model may be investigated later, only after verified project data and measurable use cases exist.

Low-risk tasks may be automated. Core architecture, save-schema, permission/security, licensing, and destructive changes require explicit human approval.

See [Internal Development Automation](INTERNAL_DEVELOPMENT_AUTOMATION.md).
