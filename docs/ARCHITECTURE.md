# Architecture

## 1. High-level structure

LWE is organized into three levels:

1. **Core runtime (Level 1)** — mandatory foundation shared by all games.
2. **Optional domain systems (Level 2)** — reusable groups of simulation capabilities selected by each game.
3. **Feature modules (Level 3)** — smaller, independently reusable capabilities used by domain systems or games.

A game assembles the systems and modules it needs and supplies its own rules, content, and initial world data.

## 2. Core responsibilities

The core runtime is expected to provide foundational services such as:

- World and world-instance lifecycle.
- Entity identity and common state interfaces.
- Simulation scheduling and controlled time advancement.
- Event dispatch and deterministic/traceable processing where practical.
- Module discovery, dependency validation, activation, deactivation, and version compatibility.
- Persistence interfaces and save/load coordination.
- Logging, diagnostics, permissions, and runtime status.
- Extension points for game-specific systems.
- Interfaces for local, browser, and future networked execution.

The exact internal design (for example ECS versus another entity model) remains an implementation decision. ECS is a candidate because it can support data-oriented simulation and modular systems, but it is not yet locked in.

## 3. Domain systems

Potential Level 2 systems include:

- Character and life simulation.
- Family and social relationships.
- Economy and trade.
- Geography and settlements.
- Organizations and institutions.
- Politics and governance.
- Education and research.
- Culture and social behavior.
- Fictional cultivation/progression systems.

A game selects the systems it needs. A system should declare its dependencies, compatibility range, data schema, and exposed interfaces.

## 4. Feature modules

Potential Level 3 modules include:

- Age and lifecycle rules.
- Personality traits.
- Household membership and kinship links.
- Occupations and work schedules.
- Education stages.
- Housing and property.
- Transactions and market prices.
- Local events and scheduled checks.
- Character needs and routine behaviors.

These examples are design candidates, not an implementation checklist.

## 5. Runtime separation

The same simulation logic should be reusable through multiple hosting modes:

- **Library mode**: simulation core runs inside the game process.
- **Standalone mode**: simulation core runs as a separate process and communicates through a documented IPC/API boundary.
- **Browser mode**: browser-compatible build, potentially using WebAssembly, with browser storage and browser lifecycle constraints.

The chosen direction is to design interfaces for both Library and Standalone modes, implement Library mode first, then add Standalone mode. Browser support is a planned delivery path; exact build technology remains open.

## 6. Game and world instances

- A game package may create multiple independent world instances.
- Each world has a unique world ID, its own time and simulation state, and its own save data.
- Creating, deleting, renaming, or switching worlds must not merge their state.
- Multiple games may reuse the same core and shared modules, but runtime world state remains isolated.

## 7. Runtime adapters

Expected adapter boundaries:

- Browser runtime and browser persistence.
- Native desktop runtime.
- Local networking for LAN multiplayer.
- Future internet networking or dedicated-server hosting.
- Future integration with a separately developed Lelele game engine.

A future game engine may embed LWE as a library/plugin, or LWE may be packaged with the engine where practical. This is a compatibility goal, not a current implementation dependency.

## 8. Simulation scale

The simulation should support different levels of detail:

- Player-nearby area: detailed simulation.
- Distant areas in the same city: more abstract simulation.
- Other cities/regions: higher-level aggregate simulation.

The system should be able to change simulation fidelity without changing the underlying identity of the world or creating contradictory state.

## 9. Time and events

The world needs a controllable clock with pause, speed adjustment, and time advancement. A hybrid event model is preferred:

- Condition-triggered events.
- Periodic checks.
- Scheduled future checks.
- Explicit causal links between events where relevant.

Event scheduling must avoid unbounded event creation and runaway processing. The exact calendar model and tick semantics remain open.

## 10. Presentation and diagnostics

LWE should define two reusable developer/player-facing facilities:

### World Observatory

A bilingual status and diagnostics panel showing relevant information such as world ID, simulation time, current region, character state, tick/scheduler status, pending events, active modules, performance, and save status. It should offer different information depths for ordinary players and developers. Its visual design must be original.

### World Command Center

A bilingual command facility combining a command line with graphical assistance, command discovery, autocomplete, and permission-aware operations. It may support querying, administration, debugging, and extension workflows. It must not copy another game's command syntax or interface.

Both are intended as core facilities with game-specific extensions and role-based permissions.
