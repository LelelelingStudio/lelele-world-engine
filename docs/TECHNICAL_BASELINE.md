# Technical Baseline

> **Status:** working baseline for the existing experimental Rust workspace. It records current choices and open questions; it does not freeze a stable public API or guarantee platform support.

## 1. Current repository facts

The default branch contains a Rust 2021 Cargo workspace with `lwe-core`, `lwe-storage`, and `lwe-cli`. The workspace uses `serde` and `serde_json`. The current save envelope is JSON and provisional. The first GitHub Actions run failed during checkout before Rust checks ran, so the toolchain and code have not yet been CI-verified. Do not describe CI as passing until a successful run is visible.

## 2. Decision summary

| Area | Stage A baseline | Reason / boundary |
|---|---|---|
| Core language | Rust, stable toolchain | Native performance, memory safety, strong cross-platform tooling |
| Build and workspace | Cargo workspace | One reproducible workspace and shared dependency resolution |
| Runtime shape | Native, local, single-process library first | Headless tests and future host applications can reuse the same Core |
| First target | 2D simulation Core | Avoid pulling 3D rendering and world systems into the first milestone |
| Execution | Bounded, explicit, deterministic single-thread simulation path | Establish correctness before parallel scheduling |
| Time | Integer logical ticks | Avoid wall-clock drift and floating-point time ambiguity |
| Entity identity | World-scoped monotonic 64-bit IDs, never silently reused | Simple persistence and traceability |
| Events | Versioned records with stable sequence ordering | Reproducible processing and diagnostics |
| Randomness | Explicit seeded, versioned random streams | Reproducible test scenarios |
| Save format | Versioned, inspectable JSON envelope for the first prototype | Small test worlds benefit from inspectability; benchmark before adopting a compact format |
| Module baseline | Built-in module descriptors and dependency validation | Validate contracts without dynamic code loading |
| UI | None required in Core; CLI/test harness first | Keep runtime headless and UI-independent |
| AI | Not required | Simulation must work without a model or network |
| License | Apache-2.0 for the current repository and releases | Preserve existing grants; any future change requires a separate decision and contributor-rights review |

## 2. Rust validation gate

Before committing to a large implementation, run a small spike on the reference Apple Silicon Mac and in CI:

- Install the current stable Rust toolchain using rustup.
- Build and test a minimal Cargo workspace from a clean checkout.
- Measure clean and incremental build time.
- Record peak memory during build and test.
- Verify formatting, linting, unit tests, and documentation tests.
- Compile on macOS and at least one Linux CI target.
- Check whether the selected dependencies support the intended targets and license policy.
- Confirm that the code remains understandable to the project's primary maintainer.

If Rust fails a material requirement, record evidence and revisit the decision before building the runtime around it. Do not switch languages based on preference alone.

## 3. Workspace and dependency policy

- Use Cargo's stable release channel; pin the toolchain after the spike.
- Commit `Cargo.lock` for the application/workspace so local and CI builds resolve the same dependency graph.
- Prefer a small dependency set and standard-library functionality where it is sufficient.
- Every third-party dependency must have a documented purpose, license, maintenance status, and target compatibility.
- Avoid pulling a full game engine, renderer, async runtime, database, or AI runtime into Stage A.
- Do not use `unsafe` in Stage A unless a concrete requirement is documented, reviewed, isolated, and tested.
- Do not create a custom allocator or custom programming language for the MVP.
- Use release profiles and benchmark settings explicitly; never compare debug-build performance with release-build claims.

## 4. ECS and data model decision

The ECS storage implementation remains an evidence-based choice, not a reason to block the first vertical slice.

Prototype the smallest representative workload against:
1. A maintained lightweight ECS crate such as `hecs`.
2. A minimal internal storage prototype only if the external option cannot satisfy required ownership, stable-ID, serialization, or query behavior.

Evaluate:
- Stable public entity identity independent of storage handles.
- Component registration and schema versioning.
- Iteration and common query cost.
- Save/load integration.
- Error handling and API clarity.
- Dependency license and maintenance health.
- Memory use for realistic small-world workloads.

Do not expose a third-party ECS crate's internal entity handle as LWE's permanent save identity. Keep an LWE-owned stable ID layer.

## 5. Determinism scope

Stage A guarantees reproducibility only for documented test scenarios with the same:
- LWE version and deterministic contract version.
- Initial world/save data.
- Input command sequence.
- Random algorithm and stream versions.
- Simulation configuration.
- Supported platform/build conditions.

The first path is single-threaded and ordered. Do not claim universal bit-identical output across every operating system, CPU, compiler, or future version. Avoid floating-point values in authoritative time and ordering decisions. Any later parallel deterministic execution requires a separate design and conformance tests.

## 6. Save and recovery baseline

The first prototype uses a versioned save envelope with:
- Magic/format identifier.
- Save format version.
- Core compatibility version.
- World ID and logical tick.
- Required module IDs/versions.
- Payload and integrity metadata.
- Explicit next entity ID / sequence counters.

Initial JSON payloads are acceptable for small test worlds and debugging. The storage interface must not expose JSON as an irreversible public API. A compact format may be evaluated after correctness and benchmark baselines exist.

Write to a temporary file, flush it, validate the completed output, then atomically replace the active save where the platform permits. Keep the previous known-good save until the new save is committed. A failed load or migration must not overwrite the source save. Unknown fields/data must be preserved or cause a clear safe refusal; never silently discard them.

## 7. Platform strategy

- Stage A development and first-class validation: Apple Silicon macOS.
- CI validation: macOS and Linux.
- Windows compilation should be added early if available, but do not claim full platform support until file replacement, paths, and recovery behavior are tested there.
- Browser/WebAssembly is a later target, not a Stage A requirement.
- Keep OS-specific file operations behind a narrow platform/storage boundary.
- Do not assume one binary runs everywhere; build and test per target.

## 8. Decisions intentionally deferred

- Public stable SDK/API and semantic-versioning policy.
- Final ECS crate/storage implementation.
- Compact/binary save format and compression.
- Async runtime and multi-thread simulation.
- Dynamic native plugins and third-party WASM sandbox.
- Network protocol, multiplayer, distributed workers/storage.
- Renderer, graphics API, audio, and full editor.
- Browser build and browser persistence guarantees.
- Any future license change for new releases; current repository license is Apache-2.0.

## 9. Acceptance of this baseline

This baseline should be revisited using implementation evidence: successful local/CI checks, dependency review, a representative ECS comparison, and save/load failure tests that preserve the last known-good save.
