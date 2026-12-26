# Repository and Workspace Structure

> **Status:** the initial workspace exists. This document records the committed layout and cautious growth rules. Do not create empty crates or directories to match a future diagram.

## 1. Current repository layout

```text
lelele-world-engine/
├── .github/
│   └── workflows/
│       └── ci.yml
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── README.md
├── CONTRIBUTING.md
├── LICENSE
├── NOTICE
├── crates/
│   ├── lwe-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── world.rs
│   │       └── event.rs
│   ├── lwe-storage/
│   │   ├── Cargo.toml
│   │   └── src/lib.rs
│   └── lwe-cli/
│       ├── Cargo.toml
│       └── src/main.rs
└── docs/
    └── project and technical documentation
```

This is the actual initial workspace layout, not the intended final structure.

## 2. Current crate responsibilities

### `lwe-core`

Contains the initial world lifecycle, entity ID allocation, logical tick, and in-memory event primitives. Its public API is experimental.

### `lwe-storage`

Contains the initial versioned JSON save envelope and load validation. The format is not stable, and recovery guarantees still need testing.

### `lwe-cli`

Runs a minimal developer demonstration. It is not a production launcher or editor.

## 3. Growth rules

Do not split a crate or add a framework because a design document gives it a name. Add a boundary only when it provides a demonstrated benefit, such as independent testing, a genuinely separate dependency/platform implementation, reuse by multiple consumers, a security boundary, or a substantial reduction in maintenance complexity.

A future testkit crate, examples, integration-test directories, and benchmarks may be added when actual tests and workloads require them. Do not create empty placeholders.

## 4. Dependency direction

Keep the initial dependency graph simple:

```text
lwe-cli ──────> lwe-core
   └──────────> lwe-storage
lwe-storage ──> lwe-core (snapshot/export contracts only)
```

Avoid cyclic dependencies. Core must not depend on the CLI, renderer, test harness, network service, or concrete storage implementation.

## 5. Public API and naming

- Crate names use the `lwe-` prefix.
- Rust modules and files use `snake_case`.
- Public types use `UpperCamelCase`; functions and methods use `snake_case`.
- Keep internal types private unless another crate genuinely needs them.
- Do not promise a stable public API during the experimental Stage A.
