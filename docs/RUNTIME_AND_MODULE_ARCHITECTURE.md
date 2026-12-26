# Runtime and Module Architecture

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

This document records the planned runtime composition and communication contracts. These are design decisions, not implemented guarantees.

## 1. Logical layers

LWE uses logical layers with explicit dependency direction. They do not require separate processes.

1. **Platform adaptation** — operating-system services, files, clocks, threads, hardware capabilities, and platform-specific integrations.
2. **Core runtime** — world lifecycle, identity, component storage/contracts, scheduling, time, events, persistence coordination, diagnostics, permissions, and module environment.
3. **Shared simulation services** — reusable cross-domain services such as LEI, LTDS, LSI, LRE, ERG, and shared random streams.
4. **Optional domain systems** — life, society, economy, education, health, justice, natural world, construction, transport, and other selected domains.
5. **Game/application layer** — game-specific rules, content, UI composition, player experience, and world configuration.

Presentation (LRI, LANI, LASI, UI/input) is a separate consumer of simulation state and a producer of user intent. It is not an authoritative simulation layer.

## 2. Dependency direction

- Lower layers expose stable contracts to higher layers.
- Core runtime does not depend on a particular game or optional domain system.
- Shared services may depend on core contracts, but should not depend on unrelated domain systems.
- Domain systems declare dependencies explicitly and must not access another module's private storage.
- Game-specific code may compose and extend supported contracts without patching core internals.
- Cycles in the declared module dependency graph are rejected unless a future, narrowly specified interface mechanism explicitly supports them. The default is an acyclic dependency graph.

## 3. Module environment — LME

**LME — Lelele Module Environment** is the planned runtime module registry and lifecycle coordinator. It is not the simulation scheduler and does not execute every module's work itself.

Responsibilities:
- Discover and register modules.
- Validate module identity, versions, manifests, dependencies, conflicts, and compatibility.
- Resolve activation order from a validated acyclic dependency graph.
- Manage module lifecycle states and controlled enable/disable operations.
- Expose documented service contracts and capability grants.
- Coordinate module data-schema registration and migration declarations.
- Report diagnostics and module health.
- Record the active module set and versions in world/save metadata.

LME delegates package installation and dependency resolution to LPM. LME handles runtime registration and activation; LPM handles package acquisition and package-level resolution. The two must share compatible manifest and version rules.

## 4. Module communication

Three primary communication mechanisms are supported:

### 4.1 Queries and direct service interfaces
Use for bounded requests that return information or a result without committing world-state changes. Examples include reading a public entity view, asking for a path estimate, or querying a service capability.

Queries should be explicit about consistency, scope, and cost. They must not expose private module storage.

### 4.2 Commands and transactions
Use when a system or player requests a world-state change. A command expresses intent; the owning domain validates permissions, preconditions, and rules. Changes that span multiple authoritative records use a transaction or a LEI-coordinated commit boundary.

A caller does not gain write access merely by holding a reference to another module's data.

### 4.3 Events and subscriptions
Use to announce validated facts or lifecycle notifications, such as a transaction committed, a person moved, or a module became active. Events are versioned contracts with defined ownership and delivery semantics.

Events are not a substitute for synchronous queries or transactional commands. Important events must not be silently dropped. Consumers should be idempotent where replay or retry is possible.

## 5. Authority and data ownership

- Every authoritative data domain has an owning system.
- Other systems use its public query and command contracts.
- LEI coordinates consequential event execution and traceability; domain owners validate domain-specific invariants.
- Presentation systems submit intent and display state; they do not directly mutate authoritative world state.
- AI and automated planners may propose commands, but validation and commit remain with the owning systems.
- External module results and client-computed results are untrusted until validated.

## 6. Module lifecycle and independent upgrades

Modules may be upgraded independently when compatibility checks pass. Before activation, LME/LPM must validate:
- Supported core and API versions.
- Required and optional dependencies.
- Conflicts and replacement rules.
- Data schema and migration availability.
- Required capabilities and permissions.
- License and attribution metadata.

Upgrade should be staged: inspect, back up or snapshot affected data, migrate on a copy or transaction where possible, run validation, then activate. Failure must leave the prior working version and data recoverable. Rollback of code does not automatically reverse committed world history; data rollback requires an explicit migration/recovery policy.

Where versions cannot safely coexist, the resolver should explain the incompatibility rather than silently replacing dependencies.

## 7. Third-party core extensions

Third parties may create extensions that add new foundational capabilities (for example, orbital simulation for a space game). Such extensions are permitted through documented extension points and manifests.

An extension must:
- Declare its identity, API compatibility, dependencies, capabilities, and data ownership.
- Use public contracts rather than patching private core internals.
- Not redefine or silently replace mandatory core invariants.
- Provide migration and compatibility policies for persisted data.
- Be independently disableable only where its owned data can be safely retained or migrated.

The term "core extension" does not grant permission to rewrite the base runtime or bypass its security boundaries. A game may define a custom core profile, but it must identify the divergence and compatibility consequences.

## 8. Runtime packaging

The logical architecture does not dictate process boundaries. The planned delivery order remains:
- Library mode first: core runs inside the game process.
- Standalone mode later: core may run as a separate process through documented IPC/API.
- Browser mode as a target, subject to browser lifecycle and storage constraints.

The same contracts should be reusable across modes. Process isolation is an implementation and deployment choice, not a requirement that every module run as a separate process.

## 9. Open implementation details

The following remain open until prototype evidence is available:
- Exact module manifest schema and API versioning policy.
- Query/command/event transport and serialization.
- Threading and scheduling model.
- Transaction boundaries and cross-domain consistency guarantees.
- Capability token representation and sandbox implementation.
- Hot reload support and its safe subset.
- Data migration tooling and rollback guarantees.
- Standalone IPC protocol.
