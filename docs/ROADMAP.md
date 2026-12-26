# Roadmap

> This is a conditional sequence of experiments, not a schedule or promise. A stage advances only when its exit criteria are demonstrated.

## Guiding rule

Build the smallest useful thing, test it, measure it, and only then decide what to add. Do not create abstractions, crates, processes, services, or subsystems solely because they appear in a long-term diagram.

## Stage A — Complete the first reliable Core slice

**Current stage.** The repository has a preliminary Rust workspace and basic runtime primitives. It is not yet a completed Core MVP.

1. Verify the existing workspace locally and in CI.
2. Define and implement the minimum component/schema contract.
3. Add a simple sequential system/query pass.
4. Connect logical ticks to event processing with bounded scheduling.
5. Make save/load cover the complete committed world state needed by the slice.
6. Test interrupted writes, corrupt input, unsupported versions, and preservation of the last known-good save.
7. Add a small end-to-end test and CLI scenario.
8. Measure memory, CPU, and save/load behavior on a documented workload.

**Exit condition:** clean checkout builds; checks and tests pass; a world can be created, mutated, advanced, saved, closed, loaded, validated, and advanced again; failure tests protect committed data; documentation matches the implementation.

## Stage B — One small simulation example

Only after Stage A passes, select one deliberately small scenario, such as a tiny settlement or household. Implement only enough domain behavior to test whether the Core is useful outside its own unit tests.

**Exit condition:** the example uses the Core boundary, produces inspectable state changes, and survives save/load. Record what was awkward, duplicated, or missing. Do not generalize a feature until a second use case demonstrates reuse.

## Stage C — Improve based on evidence

Evaluate concrete needs revealed by the example: data layout and storage size; snapshot, serialization, compression, and incremental-save strategies; entity/component iteration; event scheduling; memory growth; API ergonomics; diagnostics; and schema migration.

Compare existing libraries and formats before implementing custom alternatives. Benchmark representative workloads and retain a simple baseline.

## Stage D — Carefully expand

Only if real users or at least two working applications need the same capability, consider a stable public API, optional domain interfaces, module descriptors, a limited extension mechanism, or additional platform targets.

## Long-term research topics (not committed milestones)

Independent 3D runtime, large-scale world generation/streaming, advanced life/society/economy simulation, agent intelligence, multiplayer, distributed execution, asset pipeline, editor, launcher, package ecosystem, and cross-dimensional save conversion remain research topics. Existing design documents preserve questions, not commitments to implement all of them.

## Release policy

Do not call LWE stable, production-ready, or performance-optimized until there is a reproducible release process, documented compatibility policy, tested recovery behavior, supported platform matrix, and evidence from real applications.
