# Decisions and Open Questions

This file distinguishes confirmed design direction from choices that have not yet been made. A discussion or proposal must not be treated as a final technical decision until explicitly accepted and recorded here.

## Confirmed direction

| Topic | Current decision |
|---|---|
| Product identity | Lelele World Engine / LWE; a modular world-simulation core, not currently a standalone game engine |
| Development priority | Build the reusable simulation core before a specific game |
| Architecture | Three levels: core runtime, optional domain systems, feature modules |
| Module reuse | Shared base modules with game-specific extensions |
| Module ecosystem | Modules should be independently reusable and forkable where practical |
| World scope | Architect for a large/planet-scale world; begin implementation with a single-city scenario |
| World independence | Each game can contain multiple isolated world instances |
| Simulation philosophy | World systems and NPCs should not treat the player as the center of existence |
| Runtime modes | Design for Library and Standalone; implement Library first, Standalone later |
| Browser delivery | Browser execution is a target; local browser storage and offline asset caching are planned |
| Server requirement | No mandatory purchased server or always-on owner-operated server for local play |
| Multiplayer | LAN multiplayer; host-authoritative simulation first |
| Client computation | Off by default; requires host-owner permission, admin delegation, and device-owner consent |
| Host migration | Graceful and unexpected migration desired, guarded by explicit authorization and unique host ownership |
| Client caches | Client requests nearby environment data; host retains complete authoritative save |
| Chunk model | Uniform square base chunks with adaptive internal subdivision |
| Detail streaming | Progressive geometric/content refinement under PWDS |
| Loading controls | User-configurable chunk range; host cap in multiplayer; adaptive runtime limits |
| LOD constraint | Detail level cannot increase with distance |
| Unloading | Intelligent unloading; memory eviction does not delete world data |
| Updates | Incremental chunk updates with versions and validation |
| Diagnostics | Original bilingual World Observatory |
| Commands | Bilingual World Command Center: command line plus graphical assistance |
| Languages | Simplified Chinese and English at minimum |

## Important technical clarifications

- Static hosting distributes files; it does not keep a simulation running after the browser closes.
- Browser storage can be quota-limited or cleared. Save export/import and backups are required.
- Client environment caches are not substitutes for the host's complete authoritative save.
- The 125% capacity idea means 100% expected demand plus 25% reserve headroom, not continuous 125% utilization.
- Network distance (latency) and world-space distance are separate scheduling factors.
- Client-computed results remain untrusted until host validation.
- Host migration must prevent split-brain operation. If unique authority cannot be established, pause safely.

## Open decisions

These are not finalized:

1. Implementation language and toolchain.
2. Final open-source license for new LWE code.
3. Exact time/calendar model: a configurable foundation is a candidate, but no option has been confirmed.
4. Tick duration, scheduling semantics, deterministic replay requirements, and event ordering.
5. Entity model: ECS is a candidate, not a final commitment.
6. Module manifest format, package format, dependency resolver, and module sandbox.
7. Save format, migration strategy, and backup implementation.
8. Browser build strategy and exact WebAssembly scope.
9. Native packaging and cross-platform distribution details.
10. Chunk dimensions, coordinate system, serialization, compression, and LOD algorithms.
11. Network protocol, peer authentication, encryption, NAT traversal, and internet multiplayer design.
12. Host migration consensus/fencing implementation and recovery guarantees.
13. Client computation verification, fault tolerance, and practical reserve-capacity measurement.
14. Permission/capability model for third-party modules and admin commands.
15. Whether and how a future Lelele game engine embeds LWE.

## License note

The license has not been selected. GPLv3 and AGPLv3 were discussed as candidates, but no decision has been made. GPL and AGPL have different obligations, especially around network-provided modified versions. Existing third-party code keeps its original license; for example, Godot source code under MIT cannot simply be relabeled as GPL. Any future reuse or modification must preserve applicable notices and comply with each dependency's license.

## Decision process

When a decision is confirmed:
1. Add or update the relevant design document.
2. Record the choice and rationale here.
3. Mark replaced decisions as superseded rather than silently deleting history.
4. Use a pull request for review before merging substantial design changes into the default branch.
