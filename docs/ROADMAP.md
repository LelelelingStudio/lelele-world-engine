# Roadmap

This roadmap records staged direction, not fixed dates or delivery promises. The first product milestone and its acceptance checklist are defined in [MVP Product Definition](MVP_PRODUCT_DEFINITION.md). All stages below describe planned work unless explicitly marked implemented.

## Stage 0 — Architecture baseline
- Preserve project goals and confirmed design principles.
- Define boundaries between core runtime, domain systems, modules, games, presentation, distribution, and future engine integration.
- Define logical runtime layers, module ownership, communication contracts, and LME responsibilities.
- Define Core Engine interface, lifecycle, resource-budget, observability, and conformance-test proposals.
- Validate the Memory, Data, Execution, and Communication Engine boundaries through design review before implementation.
- Specify the LARI asset pipeline and the internal-only, local-first LDAI development-tool direction.
- Keep unresolved technical decisions visible.
- Establish documentation, testing, and contribution practices.
- Define player, developer, and maintainer-facing interface boundaries; keep the Core Runtime usable headlessly.
- Publish the glossary, design-stage Getting Started guide, contribution guidance, provisional governance, and security-reporting policy.
- Keep the first executable milestone limited to the Stage A 2D Core MVP acceptance checklist.

## Stage 1 — 2D development core
Implementation follows the [Stage A Implementation Plan](STAGE_A_IMPLEMENTATION_PLAN.md), the proposed [Technical Baseline](TECHNICAL_BASELINE.md), and the [Core Data Contracts](CORE_DATA_CONTRACTS.md).

1. Validate Rust/Cargo and dependency choices on the reference Apple Silicon Mac and CI.
2. Establish the small Cargo workspace and macOS/Linux CI gates.
3. Implement the world lifecycle and typed runtime errors.
4. Implement stable entity identity, component schemas, and a sequential system/query pass.
5. Implement integer logical time, ordered events, and versioned seeded test streams.
6. Implement coherent snapshots, versioned save/load, and failure-safe recovery.
7. Implement built-in module descriptors and dependency validation (no dynamic plugin loading).
8. Add structured diagnostics and a minimal CLI demonstration.
9. Complete integration, failure-injection, determinism, benchmark, and bounded soak tests.

The first end-to-end vertical slice is create world → create/query/update entities → advance time → process event → save → close → reload → verify → continue. Meet the Stage A acceptance checklist before describing the Core MVP as complete.

## Stage 2 — 2D Earth/society simulation
- Add basic geography and settlements.
- Add life simulation and a small number of NPC agents.
- Add households, relationships, organizations, and basic economy.
- Add procedural world generation and name generation.
- Validate coherent causality using a deliberately small fictional city/district as a separate Stage B vertical slice.
- Keep the city scenario as a test application; do not move city-specific rules into mandatory Core Runtime services.
- Add save/load, migration tests, and observability.
- Provide a minimal developer inspection path; do not require a full editor or launcher for the MVP.
- Prototype selected domain systems only as required by the test simulation.

## Stage 3 — 2D core maturity
- Improve performance, data migration, module compatibility, and testing.
- Add local application and browser delivery paths as feasible.
- Establish LAN multiplayer with host authority.
- Add optional client assistance only after the authoritative baseline is reliable.
- Publish stable 2D core interfaces and save schemas.
- Establish the 2D renderer and presentation contracts without introducing a mandatory 3D runtime.
- Prototype a minimal LARI importer and runtime asset manager for the formats required by the test game.

## Stage 4 — Independent 3D core
- Develop native 3D spatial and terrain capabilities.
- Add 3D collision, pathfinding, interior spaces, and spatial streaming.
- Implement 3D presentation integration separately from simulation.
- Preserve shared dimension-independent systems through common contracts/libraries.
- Do not require 2D runtime packages to include the 3D runtime.

## Stage 5 — Dimension compatibility
- Implement declared 3D-to-2D downgrade profiles where games support them.
- Implement Save Dimension Expansion (SDE) for 2D-to-3D save conversion.
- Add conversion preview, validation, backup, and rollback.
- Test compatibility and data preservation across core versions.

## Stage 6 — Presentation and ecosystem tooling
- Mature shared UI/input, audio, asset metadata, and diagnostics contracts.
- Add the independent animation and rendering implementations needed by each target.
- Prototype the unified Graphics Backend Interface and implement backends based on validated platform priorities; do not assume every candidate API ships at once.
- Mature LARI importers, quality variants, caching, and incremental asset updates.
- Define LPM package manifests and dependency validation.
- Define Mods-API and Mods-Dev runtime/development contracts.
- Specify LWEDM release profiles, distributor roles, and official-service configuration.
- Implement downstream distribution tooling only after component licensing and package boundaries are validated.
- Consider a local code-intelligence/model experiment only if deterministic LDAI tools show a measurable gap and a verified training corpus exists.

## Stage 7 — Complete core and open-source release preparation
- Complete API, module, save, and compatibility documentation.
- Perform security, dependency-license, and data-integrity reviews.
- Select and apply the final open-source license.
- Ensure official 2D and 3D core source code is published under the chosen compatible licensing policy.
- Tag and publish reproducible release artifacts.

## Stage 8 — Independent game development and ecosystem
- Develop separate 2D and 3D games against their respective core targets.
- Grow the reusable module ecosystem.
- Add optional cloud backup or dedicated hosting if justified.
- Explore integration with a future Lelele game engine.

## Non-goals for the early stages
- Building every planned game at once.
- Requiring a permanent central server.
- Building a custom programming language before the core is stable.
- Implementing all distributed-computation features before local simulation is reliable.
- Treating a proposed model-size target as a proven capability.
- Requiring an AI model for routine development automation or core simulation.
- Building the full asset marketplace before the local asset pipeline is reliable.
