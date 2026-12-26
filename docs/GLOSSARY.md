# LWE Glossary

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

> Status: terminology reference for the design stage. Unless a term is explicitly marked implemented elsewhere, the systems below are planned or proposed—not shipped capabilities.

Use this page as the first reference when encountering LWE abbreviations. Names may evolve before implementation; update this glossary when a canonical name or responsibility changes.

## Product and architecture

| Term | Full name | Meaning |
|---|---|---|
| LWE | Lelele World Engine | Reusable, modular world-simulation core. |
| Core Runtime | — | Mandatory runtime foundation shared by games built on LWE. |
| Domain System | — | Optional group of reusable simulation capabilities, such as life or economy. |
| Feature Module | — | Smaller optional capability that can be composed into a game. |
| World Instance | — | One independently identified and simulated world with its own state and save data. |
| Presentation | — | Rendering, animation, audio, UI, and input; consumes simulation state but does not own authoritative world state. |
| EIS | Engine Interface Standard | Proposed shared descriptor, lifecycle, dependency, resource, and diagnostics contract for logical engines. |
| LPO | Lelele Performance Optimization | Proposed cross-engine coordinator that balances performance, quality, stability, and resource use. |

## Core and simulation infrastructure

| Term | Full name | Meaning |
|---|---|---|
| ECS | Entity-Component-System | Data-oriented model separating entity identity, component data, and systems that process data. |
| ERG | Entity Relationship Graph | Proposed owner of non-spatial relationships between entities. |
| LEI | Lelele Event Infrastructure | Proposed infrastructure for scheduling, validating, processing, and tracing world events. |
| LTDS | Local Time Domain System | Proposed support for local time rates, pause, acceleration, and deceleration within a world. |
| LSI | Lelele Spatial Infrastructure | Proposed spatial hierarchy, geography, chunk, and spatial-query services. |
| LLSI | Lelele Life Simulation Infrastructure | Proposed reusable life and lifecycle simulation foundation. |
| LIAI | Lelele Intelligence Infrastructure | Proposed shared interfaces and services for agent intelligence. |
| LNAI | Lelele Native Agent Intelligence | Proposed shared runtime for processing many agents. |
| LAMS | Lelele Adaptive Memory System | Proposed memory architecture for simulated agents; detailed design remains pending. |
| LRE | Lelele Rules Engine | Proposed versioned, configurable rules execution system. |
| AMSA | Adaptive Multi-Scale Simulation Architecture | Proposed coordination of simulation fidelity across nearby and distant areas/entities. |
| LWGS | Lelele World Generation System | Proposed procedural world-generation pipeline. |
| WSS | World Seed System | Proposed hierarchical, versioned random-seed and stream management. |
| LNG | Lelele Name Generation System | Proposed linguistic rule-based name generation. |
| PWDS | Progressive World Detail Streaming | Proposed staged loading of coarse to detailed world content. |
| SDE | Save Dimension Expansion | Proposed conversion path that expands a 2D save for use by a compatible 3D core/game. |

## Core runtime engines

| Term | Meaning |
|---|---|
| Memory Engine | Manages runtime memory budgets, pools, caches, pressure response, and diagnostics; does not own persisted world data. |
| Data Engine | Manages entity/component data structures, queries, indexes, schemas, change tracking, and snapshots. |
| Execution Engine | Runs bounded tasks and manages scheduling, workers, dependencies, priorities, cancellation, and checkpoints. |
| Communication Engine | Routes queries, commands, and events; coordinates message delivery, subscriptions, and bounded transactions. |
| Storage Engine | Planned owner of persistent save/load formats, journaling, incremental saves, integrity, backup, and recovery. Its detailed design is pending. |
| Diagnostic Engine | Planned shared logging, metrics, profiling, tracing, and diagnostic export services. |
| LPAI | Lelele Platform Abstraction Interface; planned boundary for operating-system and hardware-specific services. |
| LPO | Cross-engine optimization coordinator; it does not own another engine's private data or override correctness constraints. |

## Modules, assets, and distribution

| Term | Full name | Meaning |
|---|---|---|
| LME | Lelele Module Environment | Planned runtime module registry, validation, permissions, activation, and lifecycle coordinator. |
| LPM | Lelele Package Manager | Planned package acquisition, installation, removal, and package-level dependency resolution. |
| LARI | Lelele Asset Resource Infrastructure | Planned asset identity, import, metadata, runtime variants, caching, and loading infrastructure. |
| LWEDM | LeleleWorldEngine Distribution Management | Planned LWE-specific release/distribution management and downstream distributor policy system. |
| LDAI | Lelele Development Automation Infrastructure | Internal, local-first development toolset; not a game-runtime dependency or separate public product. |
| Mods-API | — | Planned runtime contracts and infrastructure required to load supported third-party mods. |
| Mods-Dev | — | Planned development tooling for creating and validating mods. |

## Society and optional domains

| Term | Meaning |
|---|---|
| LSSI | Umbrella for reusable society simulation, including economy, politics, organizations, social structures, institutions, and history. |
| LESI | Economic simulation domain. |
| LPSI | Political simulation domain. |
| LOI | Organization infrastructure. |
| LCSI | Social structure and relationship simulation. |
| LISI | Institutions and rules domain. |
| LHSI | Historical change and social history domain. |
| LHeSI | Health and healthcare domain. |
| LEdSI | Education domain. |
| LJSi | Justice and legal-institution domain. |
| LPSecI | Public safety, risk monitoring, emergency coordination, and recovery domain. |
| LGOI | Goals, objectives, plans, and tasks for people and organizations. |
| LNWI | Natural world and environment domain. |
| LBEI | Built environment, buildings, engineering, and urban development domain. |
| LTSI | Transportation and logistics domain. |
| LEnSI | Energy systems domain. |
| LMfSI | Manufacturing and industrial production domain. |
| LAgSI | Agriculture and food production domain. |
| LSK / LExI | Scientific models and experimental workflows. |
| LCompSI | Lelele Computing Systems Infrastructure; proposed simulation domain for computing technology and its industries, not a Core Runtime engine. |

## Common technical terms

| Term | Meaning |
|---|---|
| Authoritative data | The canonical state owned and validated by one domain/system. |
| Derived data | Rebuildable data such as indexes or caches; not the sole source of truth. |
| Capability | Explicitly granted permission to use a defined service or operation. |
| Query | Bounded read request; must not commit authoritative changes. |
| Command | Request to change state; validated by the authoritative data owner. |
| Event | Notification that a validated fact or lifecycle change occurred. |
| Snapshot | Consistent view of committed data at a defined revision/commit point. |
| Checkpoint | Saved progress/state that allows a long-running task to resume. It is not necessarily a world save. |
| Determinism | Reproducibility under a defined set of versions, inputs, ordering, and platform guarantees. |
| LOD | Level of Detail; presentation or data-detail selection, not automatically a change to simulation truth. |
| MVP | Minimum Viable Product; the smallest coherent product milestone that proves the core user value. |

## Status labels

Architecture and product documents should distinguish these states:

| Label | Meaning |
|---|---|
| Confirmed direction | A project-level direction accepted for planning; it is not necessarily implemented. |
| Proposal | A design candidate that still needs review, prototype evidence, or explicit approval. |
| Open decision | A choice that has not been made; alternatives and evidence may still be evaluated. |
| Implemented | Present in the repository's implementation, covered by tests, and documented for users. |
| Deprecated | Retained for historical context but no longer recommended for new work. |

## Naming and status rules

- Prefer the full name on first use, followed by the abbreviation.
- Do not invent new abbreviations when an ordinary descriptive name is clearer.
- A glossary entry records terminology, not implementation status.
- Mark a feature as implemented only when code, tests, and user-facing documentation support that claim.
- If a name changes, update this glossary and the relevant architecture/decision documents together.
