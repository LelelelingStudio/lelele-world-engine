# LWE Core Family: 2D and 3D

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. Development sequence

The initial development phase is 2D. 2D is a development starting point, not a permanent limitation of the project.

1. Build and validate the simulation foundation through a 2D implementation.
2. Create the first 2D Earth/society simulation as a proving ground.
3. Develop the 3D core capabilities after the simulation foundation is mature.
4. Complete validation, documentation, compatibility work, and licensing before the planned public open-source release.
5. Develop 2D and 3D games as separate products after the core family is mature.

## 2. Independent core targets

The long-term target is a family of independently usable cores:

- **LWE 2D Core** — a runtime and build target optimized for 2D games and simulations.
- **LWE 3D Core** — a runtime and build target with native 3D spatial capabilities.

They should not be forcibly bundled together. They may share source libraries, schemas, algorithms, and standards where that reduces duplication, but each must be independently buildable and distributable. A 2D game must not need to ship the 3D runtime merely because both belong to LWE.

The exact source-code split is an implementation decision. Shared code should be factored into reusable libraries rather than coupling both runtimes into one mandatory package.

## 3. Shared simulation standards

The following capabilities should be dimension-independent wherever possible:

- Entity identity and component data contracts.
- World time and event protocols.
- Life, character, family, and social simulation.
- Economy, organizations, politics, and institutions.
- AI/agent interfaces and memory contracts.
- Module manifests, permissions, and versioning.
- Save metadata and migration framework.
- World generation seed hierarchy and deterministic random streams.

Spatial operations that genuinely depend on dimensionality may have separate 2D and 3D implementations behind compatible interfaces.

## 4. Compatibility is not universal equivalence

A 2D core may open or run a 3D game's data only when that game's declared compatibility profile and downgrade rules permit it. It cannot reproduce gameplay that fundamentally requires 3D physics, vertical traversal, or other unsupported spatial behavior.

Likewise, a 3D core can host a 2D game, but a 2D save does not magically contain complete 3D geometry. Missing dimensions must be expanded through explicit game-defined rules.

Every game package should declare:
- Required core family and minimum version.
- Supported dimensions.
- Required spatial features.
- Optional downgrade/upgrade converters.
- Modules and data schemas required by the game.

## 5. 3D-to-2D compatibility

When a 2D runtime encounters 3D content:
- Read and retain the original save unchanged.
- Build a compatible runtime view or derived copy.
- Apply game-provided projection/downgrade rules.
- Preserve unsupported data in an extension/compatibility area where feasible.
- Warn or refuse when essential gameplay features cannot be represented.
- Never silently destroy original 3D data.

This is a compatibility path, not a promise that every 3D game can run correctly in 2D.

## 6. 2D-to-3D Save Dimension Expansion (SDE)

**Save Dimension Expansion (SDE)** is the proposed system for converting a 2D save into a 3D-capable save.

SDE may:
- Map 2D coordinates into a 3D coordinate space.
- Assign heights using game-defined terrain and placement rules.
- Expand 2D buildings into 3D placeholders or structures when conversion data exists.
- Add 3D spatial metadata without changing stable entity identities.
- Preserve world time, event history, relationships, ownership, and other dimension-independent state.
- Record conversion version, source save identity, rules used, warnings, and validation results.

Example coordinate mapping may map a 2D point (x, y) to (x, 0, z), but the actual mapping and height assignment belong to the game/converter. It must not assume every surface is at the same elevation.

SDE requirements:
- Operate on a copy or create a new save branch.
- Preserve the original save.
- Provide a conversion preview and validation report.
- Support backup and rollback.
- Make conversion idempotence/version behavior explicit.
- Report data that cannot be converted automatically.

## 7. Open-source release principle

The project direction is that both official 2D and 3D core implementations must be open source when formally released. The exact license is still undecided and must be recorded before release. Third-party code and assets retain their original licenses; the project must not relicense code it does not own.
