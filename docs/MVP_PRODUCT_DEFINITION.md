# LWE MVP Product Definition

> **Status:** acceptance target for the first Core vertical slice. It is not a statement that all listed capabilities are implemented. See [Stage A Runtime Status](STAGE_A_RUNTIME_STATUS.md) for current evidence.

## 1. Product in one sentence

**Lelele World Engine (LWE) is a reusable, local-first world-simulation core that lets developers build different games and simulations on top of shared world, entity, time, event, data, and persistence foundations.**

LWE is not currently a general-purpose graphics engine, a ready-to-play game, or a finished simulation platform.

## 2. Who the first version is for

### Primary user: the LWE/core developer
Needs a small, testable runtime foundation with clear contracts, diagnostics, repeatable tests, and predictable resource limits.

### Secondary user: a game/simulation developer
Needs to create a world, register systems, represent entities and data, advance simulation, save/load state, and add optional domain capabilities without rewriting the core.

### Later user: a player
Will interact with games built using LWE, not with internal engine concepts such as task queues, component storage, or transaction coordinators.

The first MVP is primarily a developer-facing technology validation, not a consumer game release.

## 3. The first proving ground

The first proving ground is a **small fictional 2D city or district**. It is a deliberately limited scenario used to validate that the core can support a world that continues to evolve according to its own rules.

The later vertical slice may include:
- A small map with a few places such as homes, workplaces, and public locations.
- A limited population of simulated characters.
- Basic identity, household, residence, work, and social relationships.
- A small set of needs and simple daily routines.
- A basic economic exchange or resource loop, only when needed to test the simulation.
- Time advancement, scheduled/condition-based events, and traceable consequences.
- Save, close, reload, and continue.

This scenario is a test harness for the reusable core. It must not cause city-specific rules to become mandatory Core Runtime behavior.

## 4. MVP stages

### Stage A — Runnable 2D Core MVP

The first executable milestone should demonstrate:

1. **World lifecycle** — create, initialize, pause/advance, close, and reopen a world instance.
2. **Entity identity** — create and query entities with stable IDs; IDs are not silently reused within a world.
3. **Component model** — register component schemas, attach/read/update components through controlled APIs, and run systems over matching data.
4. **Simulation time** — advance a world clock under explicit rules; pausing must stop simulation advancement.
5. **Events** — schedule and process a small set of versioned events with traceable outcomes.
6. **Deterministic test inputs** — use versioned random streams so supported test scenarios can be reproduced under documented conditions.
7. **Persistence** — save, close, reload, validate, and continue a world without losing committed state.
8. **Module baseline** — register a small built-in module set and reject invalid dependencies or incompatible versions.
9. **Diagnostics** — expose actionable errors, logs, world status, and basic resource measurements.
10. **Automated tests** — test lifecycle, identity, component operations, time, event behavior, persistence, and failure handling.

A feature is accepted only when it has tests and documented behavior. A design document or subsystem name alone does not satisfy an acceptance criterion.

### Stage B — Small-city simulation vertical slice

After Stage A is stable, use the same core to demonstrate a small fictional city:
- Characters have identity and a limited set of needs/states.
- Characters can have households, residences, work, and relationships.
- Simple rules generate actions and world changes.
- The world advances without requiring the player to directly trigger every action.
- Important changes are traceable and save/load correctly.
- Simulation can run at different speeds and pause safely.
- A basic inspection view helps a developer understand what is happening.

The vertical slice should use a deliberately small population and bounded systems. Population size and performance thresholds will be selected from benchmark evidence, not guessed in advance.

## 5. Explicit non-goals for the first MVP

The first MVP does not require:
- A 3D runtime or 3D renderer.
- A complete planet-scale simulation.
- Every planned domain system.
- A finished mod marketplace or public module hub.
- Internet multiplayer, distributed workers, or distributed storage.
- A permanent cloud server.
- A mandatory language model or the proposed LWM-20 model.
- A full visual editor or consumer-facing launcher.
- Every graphics, audio, animation, or asset format.
- A guarantee of bit-identical deterministic results across every platform.

These remain possible future directions and must not block the first local 2D Core MVP.

## 6. Product requirements

### Correctness and data safety
- Authoritative world state must not be discarded to improve performance.
- Save/load and migration failures must be visible and recoverable.
- Unknown persisted data must not be silently deleted.
- Commands that change state must be validated by the authoritative owner.
- AI, modules, and external inputs cannot bypass ownership or permission checks.

### Usability
- A new developer should be able to follow one documented path to create and run a minimal world once an executable prototype exists.
- Errors should explain what failed, where it failed, and what safe next action is available.
- Internal complexity should be hidden from ordinary players unless they explicitly open developer tools.
- Simplified Chinese and English are the initial documentation/tooling language targets.

### Resource awareness
- Local execution is the baseline; a hosted service is not required.
- Resource limits and performance targets must be measured on named test devices.
- The initial development reference includes an Apple Silicon Mac with 16 GB unified memory. This is a test reference, not a universal minimum specification.
- Memory, CPU, storage, and background work should be bounded and observable.

## 7. MVP acceptance checklist

Stage A is ready for review when all applicable items pass:

- [ ] A clean checkout can be built using documented, supported prerequisites.
- [ ] A minimal world can be created and shut down cleanly.
- [ ] World instances have independent identity and state.
- [ ] Entity IDs remain stable and are not silently reused.
- [ ] Components can be registered, queried, and updated through documented ownership rules.
- [ ] A system can process a defined entity set.
- [ ] World time can advance, pause, and resume according to documented semantics.
- [ ] A scheduled event can be validated, processed, and traced.
- [ ] A seeded test scenario can be reproduced within the documented determinism scope.
- [ ] A world can be saved, closed, loaded, validated, and continued.
- [ ] Interrupted or invalid saves fail safely without destroying the last known-good save.
- [ ] Invalid module dependencies/versions are rejected with actionable diagnostics.
- [ ] Automated tests cover normal paths and important failure paths.
- [ ] Basic CPU, memory, storage, and operation-duration measurements can be collected.
- [ ] Documentation distinguishes implemented behavior from planned behavior.

Stage B is reviewed separately and must not be used to imply that Stage A is incomplete if the core acceptance criteria already pass.

## 8. Benchmark policy

Do not publish performance claims such as "supports a huge number of NPCs" without a reproducible workload and results.

Each benchmark record should include:
- Core commit/version and build configuration.
- Device model, OS, memory, and power mode where relevant.
- World/test dataset and random seed/version.
- Entity and component counts.
- Task/concurrency settings.
- Warm-up and measurement duration.
- Median and tail latency where applicable.
- CPU and memory usage, storage I/O, and failure counts.
- Whether the result is a cold-start, warm-run, or long-duration measurement.

Performance thresholds will be selected after a baseline implementation exists.

## 9. Release gates

A public developer preview should not be declared until:
1. Stage A acceptance tests pass.
2. A reproducible build/test path is documented.
3. Save format/version behavior is documented.
4. Known limitations and supported platforms are stated.
5. License and third-party notices are resolved.
6. A security reporting path and contribution process are published.

## 10. Scope discipline

The MVP is intentionally smaller than the long-term architecture. Do not add subsystems, crates, processes, services, or dependencies unless the vertical slice demonstrates a need. Reuse mature libraries where appropriate. Favor a sequential, inspectable design over speculative concurrency or abstraction. See [Project Principles](PROJECT_PRINCIPLES.md).

## 11. Relationship to the long-term architecture

This MVP narrows implementation order, not the long-term vision. The broader architecture may continue to document 3D, multiplayer, distributed computation, AI, advanced domain systems, and ecosystem tooling. Those proposals must remain optional and must not become dependencies of the first local 2D Core MVP.
