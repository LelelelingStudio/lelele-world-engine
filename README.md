# Lelele World Engine

**Lelele World Engine (LWE)** is a planned, modular world-simulation core. Its purpose is to provide reusable simulation infrastructure for multiple independent games and simulation projects.

> Current status: architecture and product design stage. This repository records confirmed direction and open decisions; it does not imply that the engine is already implemented.

## Project principles

- Build a reusable simulation core before building a specific game or a separate game engine.
- Separate the shared core, optional domain systems, feature modules, and game-specific content.
- Keep each game instance and each world instance independent.
- Support local execution first, with browser and native application delivery paths.
- Do not require the project owner to operate a permanent server.
- Design multiplayer as host-authoritative first; optional client computation must be explicitly authorized and validated.
- Keep the world simulation independent from rendering and presentation.
- Keep all names, settings, maps, characters, assets, and expressive content original.

## Documentation

- [Project overview](docs/PROJECT_OVERVIEW.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Module system](docs/MODULE_SYSTEM.md)
- [World streaming and chunks](docs/WORLD_STREAMING.md)
- [Multiplayer and host migration](docs/MULTIPLAYER.md)
- [Distributed computation and client caching](docs/DISTRIBUTED_COMPUTING.md)
- [Decisions and open questions](docs/DECISIONS.md)
- [Roadmap](docs/ROADMAP.md)

## Naming

- Project: **Lelele World Engine**
- Short name: **LWE**
- Precise description: **Lelele World Engine Core / 了了了世界模拟内核**
- The term “world simulation core” is intentional: LWE is not currently the planned standalone game engine.

## Project status

No implementation language, final license, save format, network protocol, or time-calendar model has been finalized. See [Decisions and open questions](docs/DECISIONS.md).

## Language

The documentation aims to support Simplified Chinese and English. English is the canonical filename and identifier language; Chinese explanations may be added alongside it.
