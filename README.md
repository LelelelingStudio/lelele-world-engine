# Lelele World Engine

**Lelele World Engine (LWE)** is a planned, modular world-simulation core for building multiple independent games and simulation projects.

> Current status: architecture and product design stage. This repository records design direction and open decisions; it does not imply that the engine or proposed AI model is already implemented.

## Core principles

- Build a reusable simulation core before building specific games or a separate game engine.
- Start development with a 2D core and a 2D Earth simulation, then develop an independent 3D core.
- Keep the 2D and 3D core targets independently buildable and distributable; share common standards and libraries without forcing one runtime package.
- Support safe compatibility conversion between dimensions, including 2D-to-3D Save Dimension Expansion (SDE).
- Separate simulation from rendering and presentation.
- Keep the core, optional domain systems, feature modules, and game-specific content separate.
- Give every game/world instance independent identity, time, state, and saves.
- Support local execution first; do not require a permanent owner-operated server.
- Use host-authoritative multiplayer first. Optional client computation requires explicit consent and validation.
- Make world generation procedural, coherent, versioned, and reproducible through a hierarchical seed system.
- Share AI infrastructure across games; compact model inference is optional and never required for core simulation.
- Allow downstream product teams to manage their own packaging, branding, official mod services, and release channels within applicable component licenses.

## Documentation

### Project foundation
- [Project overview](docs/PROJECT_OVERVIEW.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Module system](docs/MODULE_SYSTEM.md)
- [Runtime and module architecture](docs/RUNTIME_AND_MODULE_ARCHITECTURE.md)
- [Core runtime engine contracts and infrastructure](docs/CORE_RUNTIME_ENGINES.md) — EIS, Memory, Data, Execution, Communication, and LPO design proposals
- [Decisions and open questions](docs/DECISIONS.md)
- [Roadmap](docs/ROADMAP.md)

### Simulation and world systems
- [Core simulation infrastructure](docs/SIMULATION_INFRASTRUCTURE.md)
- [Society, economy, politics, and organizations](docs/SOCIETY_SIMULATION.md)
- [Domain systems: health, education, justice, public safety, goals, and tasks](docs/DOMAIN_SYSTEMS.md)
- [Procedural world generation and seeds](docs/WORLD_GENERATION.md)
- [2D/3D core family and save conversion](docs/CORE_FAMILY_2D_3D.md)
- [Intelligence and AI infrastructure](docs/INTELLIGENCE_AND_AI.md)
- [World streaming and chunks](docs/WORLD_STREAMING.md)

### Presentation and assets
- [2D/3D rendering, graphics backends, animation, audio, UI, and input](docs/PRESENTATION_ARCHITECTURE.md)
- [Asset and resource pipeline](docs/ASSET_PIPELINE.md)

### Development tooling
- [Internal development automation (LDAI)](docs/INTERNAL_DEVELOPMENT_AUTOMATION.md) — internal design document; not a separate public product or game-runtime dependency.

### Multiplayer and distribution
- [Multiplayer and host migration](docs/MULTIPLAYER.md)
- [Distributed computation and client caching](docs/DISTRIBUTED_COMPUTING.md)
- [Distribution management and downstream distributor permissions](docs/DISTRIBUTION_MANAGEMENT.md)

## Naming

- Project: **Lelele World Engine**
- Short name: **LWE**
- Description: **Lelele World Engine Core / 了了了世界模拟内核**
- LWE-specific distribution management: **LWEDM — LeleleWorldEngine Distribution Management**
- Runtime module environment: **LME — Lelele Module Environment**
- Asset/resource infrastructure: **LARI — Lelele Asset Resource Infrastructure**
- Internal development automation: **LDAI — Lelele Development Automation Infrastructure**

LWE is a world-simulation core, not currently the planned standalone graphics/game engine. LWE-specific systems use the LeleleWorldEngine naming namespace where appropriate; studio-wide projects remain free to use their own naming.

## Project status

No implementation language, final open-source license, save serialization format, network protocol, or final runtime technology has been selected. LWM-20 is a proposed approximately 20 MB model target, not an existing or validated model. LDAI is planned as a local-first internal toolset; its first version does not require a language model. See [Decisions and open questions](docs/DECISIONS.md).

## Language

Documentation aims to support Simplified Chinese and English. English is used for canonical filenames and identifiers; Chinese explanations may be added alongside them.
