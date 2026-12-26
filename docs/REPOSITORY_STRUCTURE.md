# Repository and Workspace Structure

> **Status:** the initial workspace exists. This document distinguishes current files from possible future organization; do not create empty crates or directories just to match a diagram.

## 1. Design rules

- Keep the first workspace small; split crates only when a boundary improves testing, ownership, or reuse.
- Keep simulation authority inside the Core. CLI, future UI, and presentation code are consumers.
- Keep storage implementation behind a narrow interface.
- Keep the first built-in module registry simple; do not build a dynamic plugin loader.
- Keep test fixtures and benchmark workloads separate from production runtime code.
- Use stable English names for paths, crate names, public identifiers, and serialized keys where practical.

## 2. Current repository and possible growth

```text
lelele-world-engine/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── clippy.toml
├── README.md
├── CONTRIBUTING.md
├── LICENSE                 # add only after license decision
├── docs/
│   ├── ...
│   ├── TECHNICAL_BASELINE.md
│   ├── REPOSITORY_STRUCTURE.md
│   ├── STAGE_A_IMPLEMENTATION_PLAN.md
│   ├── CORE_DATA_CONTRACTS.md
│   └── TESTING_AND_QUALITY.md
├── crates/
│   ├── lwe-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── world/
│   │       ├── entity/
│   │       ├── component/
│   │       ├── system/
│   │       ├── time/
│   │       ├── event/
│   │       ├── module_registry/
│   │       └── diagnostics/
│   ├── lwe-storage/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── format/
│   │       ├── save/
│   │       ├── load/
│   │       ├── validation/
│   │       └── recovery/
│   ├── lwe-testkit/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── fixtures/
│   │       └── scenarios/
│   └── lwe-cli/
│       ├── Cargo.toml
│       └── src/
│           └── main.rs
├── examples/
│   └── minimal-world/
├── tests/
│   ├── world_lifecycle.rs
│   ├── entity_component.rs
│   ├── time_and_events.rs
│   ├── save_load.rs
│   └── module_validation.rs
├── benches/
│   ├── entity_iteration.rs
│   ├── component_query.rs
│   └── save_load.rs
└── .github/
    └── workflows/
        └── ci.yml
```

The committed workspace currently contains `lwe-core`, `lwe-storage`, and `lwe-cli`. A testkit crate, examples, benches, and deeper module directories are not present yet. Add them only when code and tests need them.

## 3. Initial crate responsibilities

### `lwe-core`
Owns world lifecycle, stable entity IDs, component/system contracts, logical time, event ordering, built-in module descriptors, and structured runtime errors. It must not depend on a renderer, CLI, network service, or concrete disk format.

### `lwe-storage`
Owns save envelope encoding/decoding, validation, atomic write strategy, backup/recovery behavior, and migration entry points. It consumes a documented world snapshot/export interface; it does not directly mutate live world state while loading.

### Future `lwe-testkit` (not present)

Add this only if shared fixtures or scenario helpers are genuinely reused.

### `lwe-testkit`
Owns reusable test fixtures, deterministic seeds, scenario builders, assertions, and small benchmark datasets. It must not become a runtime dependency of shipped applications.

### `lwe-cli`
Provides a minimal way to run the demonstration scenario, inspect status, save/load, and emit diagnostics. It is a development harness, not a full launcher or editor.

## 4. What stays together initially

Do not create a separate crate for every planned Engine. The following remain logical modules inside `lwe-core` until there is a concrete reason to split them:
- Execution/scheduling.
- Memory budgets and cache accounting.
- Communication contracts.
- Module lifecycle and capabilities.
- Diagnostics.
- Configuration.

Likewise, do not create separate crates for every domain system before at least one real consumer demonstrates a reusable boundary.

## 5. Dependency direction

Allowed initial direction:

```text
lwe-cli ───────┬──> lwe-core
               └──> lwe-storage
lwe-storage ───────> lwe-core (snapshot/export contracts only)
lwe-testkit ───────> lwe-core + lwe-storage (test/dev use)
examples/tests ────> public crate APIs
```

Core must not depend on CLI, testkit, examples, renderer, or storage implementation. Avoid cyclic crate dependencies. If a future shared type crate becomes necessary, extract it only after the API shape is stable.

## 6. Naming and public API

- Crate names use `lwe-` prefix.
- Rust modules and files use `snake_case`.
- Public types use `UpperCamelCase`; functions and methods use `snake_case`.
- Keep internal types private unless another crate genuinely needs them.
- Do not promise a stable public API during Stage A.
- Avoid exposing third-party crate types in long-lived LWE public interfaces.

## 7. Growth triggers

Split a module into a crate only when at least one is true:
- It needs an independent dependency set or platform implementation.
- It has a clear ownership boundary and can be tested independently.
- It is reused by more than one application or target.
- It materially reduces compile time or review complexity.
- It needs a separate security or capability boundary.

A diagram or planned Engine name alone is not sufficient reason to create a crate.
