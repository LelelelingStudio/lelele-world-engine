# Core Simulation Infrastructure

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

This document records the current design proposals for the foundational simulation systems. Names and boundaries may be refined before implementation.

## 1. Entity and component foundation

The current preferred direction is an Entity-Component-System (ECS) architecture with extension points.

- An Entity is a stable identity, not a container for every behavior.
- Components hold data.
- Systems process compatible component data in batches.
- Components may be core, domain-specific, game-specific, or temporary.
- Entity IDs are stable and never reused within a world.
- Importing entities into another world requires an explicit identity mapping.
- Destruction, death, or deregistration changes lifecycle state; it does not automatically erase historical records.

Entity relationships are managed separately through an Entity Relationship Graph (ERG), supporting typed, directed/undirected, temporary/permanent, and historical relationships. Spatial location, ownership, family, employment, and social relationships must remain distinct relationship types.

ECS is the current design direction, but implementation details and storage layout remain open.

## 2. LEI — Lelele Event Infrastructure

LEI is the event infrastructure for traceable, schedulable, recoverable world changes.

### Event sources and types
Events may originate from entities, environment systems, economy, modules, players, time systems, or external inputs. Types may include condition-triggered, scheduled, periodic, state-change, player, system, and external events.

### Lifecycle
Proposed normal lifecycle:
Created → Validated → Scheduled → Executing → Committed → Archived.

Additional states include Cancelled, Failed, and Waiting. Failures need bounded retry policies.

### Correctness
- Events have stable IDs and execution versions.
- Handlers should be idempotent where possible.
- Dependencies and causal relationships are explicit.
- Independent work may execute in parallel.
- Critical operations such as transactions require atomic commit semantics.
- Multiplayer authority validates and commits authoritative outcomes.
- Cross-time-domain events retain both world-standard and domain-local time metadata.

### Mod API
Modules may register event types, subscribe to permitted events, submit events, provide handlers, declare dependencies, and query authorized history. They may not bypass permissions, rewrite authoritative history, or create unbounded high-frequency workloads.

## 3. LTDS — Local Time Domain System

LTDS allows different regions or spaces in one world to advance at different rates.

Examples include ordinary areas, accelerated spaces, slowed spaces, and paused areas. Domains may be nested; child rates inherit and multiply through the hierarchy, subject to configured minimum/maximum limits and conflict rules.

Entity time behaviors:
- DOMAIN_BOUND — follows its current domain.
- GLOBAL_BOUND — follows world-standard time.
- CUSTOM_CLOCK — uses a custom time rule.
- TIME_IMMUNE — does not advance with ordinary time progression.

Boundary policies and cross-domain interaction rules must be explicit. Transactions crossing domains must remain atomic.

The first core version supports forward time, pause, acceleration, and deceleration—not native historical time reversal. Future modules may implement local rollback or branching timelines through snapshot, history, diff, rollback-request, and conflict-check interfaces, subject to owner permissions.

History design is expected to combine snapshots, incremental records, and event logs. Multiplayer host authority controls authoritative time-domain state.

## 4. LSI — Lelele Spatial Infrastructure

LSI manages world space, geography, terrain, chunks, spatial queries, interiors, and streaming.

### Coordinate and hierarchy
The proposed base is a 3D-capable coordinate foundation with configurable game units and hierarchical/local coordinate frames. 2D runtime support can use a 2D adapter without forcing the 3D runtime into the same package.

World hierarchy may include universe, galaxy, planet, continent, country/region, city, district, parcel, building, room, and local space. Games may omit levels. Spatial containment is distinct from topology such as adjacency, entrances, exits, and connections.

### Terrain and space
Terrain data may be layered into elevation, surface, geology, hydrology, vegetation, climate, biome, resources, and structures. Ecology is simulated separately from terrain geometry.

Buildings can contain floors, rooms, entrances, exits, and internal spaces. Special spaces may include caves, underground networks, pocket spaces, or space stations.

### Queries and streaming
Spatial queries include radius, area, nearest, range, collision, path, region, and visibility. Internal indexes may vary by data and workload.

LSI integrates with chunk streaming and Progressive World Detail Streaming (PWDS). Rendering detail and simulation fidelity are separate: distant rendering may be simplified, but important ownership, economy, and event state must not disappear.

## 5. LLSI — Lelele Life Simulation Infrastructure

LLSI is the reusable life simulation foundation, not a human-only subsystem.

Potential life categories include humans, animals, plants, and fictional life forms. Game-specific modules define their detailed biology and rules.

Proposed subsystems:
- Life Cycle: birth/creation, growth, aging, death/end-of-life.
- Biology: body structure and physiological state.
- Personality: traits, preferences, habits, individual variation.
- Psychology: emotions and psychological state.
- Needs: food, rest, safety, social and other needs.
- Cognition: perception, memory access, and decision inputs.
- Skills: abilities, learning, and experience.
- Behavior: action selection and execution interfaces.
- Genetics: inherited traits and variation.
- Reproduction: abstract biological rules and generational relationships.

Life state, decision-making, and action execution remain separate. LLSI owns life-related state and rules; LIAI/LNAI proposes decisions; LEI and domain systems validate and commit world changes.

## 6. AMSA — Adaptive Multi-Scale Simulation Architecture

AMSA is a cross-system performance architecture, not merely an LSSI feature.

Proposed simulation fidelity levels:
- S0: detailed simulation for nearby, active, or critical entities.
- S1: normal simulation for ordinary active entities.
- S2: aggregate simulation for distant populations, markets, and groups.
- S3: macro simulation for distant regions and long-term trends.

Changing fidelity must preserve world continuity and important invariants. Critical events and consequential state changes cannot be discarded merely because an entity is distant. Fidelity transitions need explicit aggregation and reconciliation rules.
