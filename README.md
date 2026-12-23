# Lelele World Engine

**Lelele World Engine (LWE)** is a planned, reusable world-simulation core for developers who want to build different games and simulations on shared foundations for worlds, entities, time, events, data, and persistence.

> **Project status: design stage.** This repository currently contains product and architecture specifications. There is no runnable engine release, SDK, installer, supported build command, or stable public API yet.

## What problem is LWE trying to solve?

Different simulation games often need to rebuild similar foundations: world state, entity identity, time, events, relationships, persistence, resource management, and extension boundaries.

LWE aims to provide those capabilities as a reusable core, while keeping genre-specific rules and content outside the mandatory runtime. A game should select the domain systems and modules it needs rather than inherit every planned feature.

## The first product milestone

The first executable target is a **local-first 2D Core Runtime**. Its initial proving ground is a small fictional city or district—not a planet-scale simulation.

The first Core MVP is intended to validate:
- World-instance lifecycle and independent world state.
- Stable entity identity and a documented component model.
- Controlled simulation time and traceable events.
- Reproducible test scenarios within a defined determinism scope.
- Reliable save/load and basic recovery behavior.
- Basic module registration, dependency validation, and diagnostics.
- Automated tests and measurable resource usage.

After the core milestone is stable, a small-city simulation vertical slice can validate characters, households, work, relationships, simple routines, and world evolution.

See [MVP Product Definition](docs/MVP_PRODUCT_DEFINITION.md) for scope, non-goals, and acceptance criteria.

## What LWE is—and is not

**LWE is:**
- A reusable world-simulation core, not tied to one genre.
- Modular: optional domain systems and feature modules can be composed for each game.
- Local-first: basic local execution must not require a permanent hosted server.
- Designed to separate authoritative simulation from rendering and presentation.
- Planned to support independent 2D and 3D core/runtime targets over time.

**LWE is not currently:**
- A ready-to-play game.
- A general-purpose graphics engine.
- A finished game-development SDK or mod marketplace.
- A distributed simulation service that requires cloud infrastructure.
- A project with a validated 20 MB AI model; LWM-20 is only a proposed optional target.

## Architecture at a glance

There are two complementary architecture views:

1. **Composition levels:** Core Runtime → optional Domain Systems → Feature Modules. These describe what a game assembles.
2. **Runtime dependency layers:** Platform Adaptation → Core Runtime → Shared Simulation Services → Optional Domain Systems → Game/Application. These describe dependency direction.

Presentation (rendering, animation, audio, UI, and input) is a separate consumer of simulation state, not another authoritative simulation layer.

The 2D and 3D targets may share contracts and libraries, but a 2D product must not be forced to ship the 3D runtime.

## Who should read this repository?

- **Engine developers:** review the Core Runtime contracts, MVP acceptance criteria, and technical decisions.
- **Game/simulation developers:** evaluate the module model and domain-system boundaries.
- **Potential contributors:** start with the contribution guide; documentation and design review are the most useful contributions at this stage.

Ordinary players will primarily use games built with LWE, not the internal engine tools.

## Start here

- [Getting Started](docs/GETTING_STARTED.md) — honest project orientation and current limitations.
- [MVP Product Definition](docs/MVP_PRODUCT_DEFINITION.md) — first product milestone and acceptance checklist.\n- [Technical Baseline](docs/TECHNICAL_BASELINE.md) — proposed Rust/toolchain and runtime choices.\n- [Repository Structure](docs/REPOSITORY_STRUCTURE.md) — proposed workspace and crate boundaries.\n- [Core Data Contracts](docs/CORE_DATA_CONTRACTS.md) — Stage A world, entity, time, event, and save semantics.\n- [Stage A Implementation Plan](docs/STAGE_A_IMPLEMENTATION_PLAN.md) — phased executable tasks and exit gates.\n- [Testing and Quality](docs/TESTING_AND_QUALITY.md) — automated tests, CI, and benchmark policy.
- [Project Overview](docs/PROJECT_OVERVIEW.md) — purpose, world philosophy, and long-term direction.
- [Architecture](docs/ARCHITECTURE.md) — high-level architecture and ownership boundaries.
- [Glossary](docs/GLOSSARY.md) — abbreviations and technical terms.
- [User Experience and Developer Tooling](docs/UX_AND_TOOLING.md) — player, developer, and Core Inspector boundaries.
- [Roadmap](docs/ROADMAP.md) — staged development direction.
- [Decisions and Open Questions](docs/DECISIONS.md) — confirmed direction and unresolved choices.
- [Contributing](CONTRIBUTING.md) — how to review and propose changes.
- [Governance](GOVERNANCE.md) — provisional decision process.
- [Security Policy](SECURITY.md) — responsible vulnerability reporting.
- [Code of Conduct](CODE_OF_CONDUCT.md) — community expectations.
- [Support](SUPPORT.md) — where to find project information.

## Technical documentation

### Core runtime and modules
- [Core Runtime Engine Contracts](docs/CORE_RUNTIME_ENGINES.md) — EIS, Memory, Data, Execution, Communication, and LPO design proposals.
- [Runtime and Module Architecture](docs/RUNTIME_AND_MODULE_ARCHITECTURE.md)
- [Module System](docs/MODULE_SYSTEM.md)

### Simulation and world systems
- [Core Simulation Infrastructure](docs/SIMULATION_INFRASTRUCTURE.md)
- [Society, Economy, Politics, and Organizations](docs/SOCIETY_SIMULATION.md)
- [Domain Systems](docs/DOMAIN_SYSTEMS.md)
- [Procedural World Generation and Seeds](docs/WORLD_GENERATION.md)
- [2D/3D Core Family and Save Conversion](docs/CORE_FAMILY_2D_3D.md)
- [Intelligence and AI Infrastructure](docs/INTELLIGENCE_AND_AI.md)
- [World Streaming and Chunks](docs/WORLD_STREAMING.md)

### Presentation, assets, and operations
- [Presentation Architecture](docs/PRESENTATION_ARCHITECTURE.md)
- [Asset and Resource Pipeline](docs/ASSET_PIPELINE.md)
- [Multiplayer and Host Migration](docs/MULTIPLAYER.md)
- [Distributed Computation and Client Caching](docs/DISTRIBUTED_COMPUTING.md)
- [Distribution Management](docs/DISTRIBUTION_MANAGEMENT.md)
- [Internal Development Automation (LDAI)](docs/INTERNAL_DEVELOPMENT_AUTOMATION.md) — internal, local-first tooling; not a game-runtime dependency.

## License

The current repository is licensed under the **Apache License, Version 2.0**.
It permits commercial use, modification, and distribution, including distribution
of closed-source applications that use or derive from the project, subject to the
license terms. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

The current Apache-2.0 license does **not** require games or applications built
with LWE to display an LWE splash screen or startup animation. The project may
evaluate a different license for future versions, but any change must respect
rights already granted for existing Apache-2.0 releases and the rights of
third-party contributors. The LWE name and logo are not granted for general
branding or endorsement merely by the software license.

## Project status and open decisions

Rust with Cargo is the proposed Stage A implementation baseline, subject to the validation gate in [Technical Baseline](docs/TECHNICAL_BASELINE.md). The final open-source license, long-term save format, network protocol, and later runtime technologies remain unresolved. Proposed subsystem names and architecture documents are not evidence of implemented features.

The initial development reference includes an Apple Silicon Mac with 16 GB unified memory. This is a test reference, not a validated minimum hardware specification or performance guarantee.

The project intends to support Simplified Chinese and English. English is used for canonical filenames and identifiers; Chinese explanations may be added alongside them.
