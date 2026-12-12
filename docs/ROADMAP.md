# Roadmap

This roadmap records a staged direction, not fixed dates or promises.

## Stage 0 — Design baseline
- Preserve confirmed project goals and architecture.
- Define boundaries between the core, domain systems, feature modules, games, and any future game engine.
- Keep unresolved decisions visible.
- Establish documentation and contribution practices.

## Stage 1 — Minimal simulation core
Candidate scope:
- World instance lifecycle and identity.
- Basic world clock and controlled time advancement.
- Entity identity and minimal state model.
- Event and scheduler foundation.
- Module registration and dependency validation.
- Logging and diagnostics.
- Basic save/load interfaces.
- Small repeatable test-world scenarios.

The implementation language and internal entity model must be selected before implementation.

## Stage 2 — First domain systems
Build a small set of reusable systems for a single-city prototype, such as character lifecycle, relationships, geography, and basic economy. Keep systems independently testable and versioned.

## Stage 3 — Local application and browser paths
- Implement Library-mode integration first.
- Add native local application packaging.
- Explore browser-compatible execution and local persistence.
- Provide save export/import and recovery.
- Establish resource caching and progressive loading foundations.

## Stage 4 — LAN multiplayer
- Host-authoritative world sessions.
- Join/leave flow and permission controls.
- Validated client input.
- Reliable save/checkpoint behavior.
- LAN discovery and connection security.

## Stage 5 — Optional client assistance
Only after the host-authoritative baseline is reliable:
- Explicit host, administrator, and device-owner permissions.
- Task eligibility and scheduling.
- Checkpointing and task recovery.
- Result validation and safe reassignment.
- Resource and thermal limits.

## Stage 6 — Advanced world scale and ecosystem
- Advanced simulation levels of detail.
- Progressive World Detail Streaming (PWDS) and adaptive chunk refinement.
- Independent module repositories and third-party contribution workflow.
- Optional cloud backup or dedicated hosting.
- Future integration with a separately developed Lelele game engine.

## Immediate non-goals
- Building every planned game simultaneously.
- Requiring a permanent central server.
- Building a custom programming language before the core is stable.
- Implementing all distributed-computation features before local simulation is reliable.
- Selecting technology only because it is fashionable; toolchain size, cross-platform support, browser feasibility, maintainability, and the available development environment all matter.
