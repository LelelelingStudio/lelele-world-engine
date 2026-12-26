# Lelele World Engine

**Lelele World Engine (LWE)** is an experimental, local-first world-simulation core. It explores reusable foundations for world state, entities, typed components, deterministic systems, logical time, events, and persistence.

> **Project status: early implementation.** The Stage A runtime now has a working, tested vertical slice, but it is not a finished engine, stable SDK, game framework, or production-ready simulation platform. Public APIs and save formats may change.

## What exists today

- `lwe-core`: independent worlds, monotonic external entity IDs, a typed component registry backed by `hecs`, versioned component schemas, and deterministic component queries.
- `SystemSchedule`: sequential systems ordered by explicit priority and registration order. System closures receive a restricted `SystemContext` that enforces declared component reads and writes for its supported APIs.
- Logical tick runner: each step increments the tick, processes due events, then runs systems in that order.
- Event processing: versioned event IDs and payloads, deterministic priority/sequence ordering, cancellation, and a per-tick processing budget.
- `lwe-storage`: versioned JSON snapshots containing world state, typed component data, and pending events. Save files are written to a unique temporary file and validated before replacement.
- `lwe-cli`: an end-to-end sample that runs systems and events, saves, reloads, resumes, continues simulation, and saves again.
- GitHub Actions: formatting, Clippy, workspace tests, CLI execution, and a diagnostic ECS comparison.

The latest development branch passed all configured checks in GitHub Actions run [51950517483](https://github.com/LelelelingStudio/lelele-world-engine/actions/runs/51950517483). The implementation remains experimental; see [Stage A Runtime Status](docs/STAGE_A_RUNTIME_STATUS.md) for exact limits and outstanding work.

## Immediate goal

Harden the working vertical slice rather than expanding scope: define save-format migration behavior, verify replacement and durability on supported operating systems, add bounded soak/resource measurements, and run representative benchmarks on the target Apple Silicon device.

The engine does **not** yet include rendering, 3D, multiplayer, a general-purpose module marketplace, parallel system execution, or a stable public SDK. See [MVP acceptance criteria](docs/MVP_PRODUCT_DEFINITION.md) and the [implementation plan](docs/STAGE_A_IMPLEMENTATION_PLAN.md).

## Project principles

Proceed through small, testable increments. Reuse existing libraries and proven techniques when appropriate. Design documents are hypotheses—not evidence that a capability exists or a commitment to build every proposed subsystem.

- [Project principles and scope](docs/PROJECT_PRINCIPLES.md)
- [项目原则（简体中文）](docs/PROJECT_PRINCIPLES.zh-CN.md)
- [Project overview](docs/PROJECT_OVERVIEW.md)
- [Roadmap](docs/ROADMAP.md)
- [Getting started](docs/GETTING_STARTED.md)

## Workspace

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p lwe-cli
cargo run --release -p lwe-core --example ecs_comparison
```

## Attribution

Lelele World Engine is developed by **Leleleling Studio (了了了岭工作室)**. Applications built with LWE are encouraged to visibly credit “Powered by Lelele World Engine” and “Made with Leleleling Studio”. The current Apache-2.0 license does not mandate a startup splash screen; see [LICENSE](LICENSE) and [NOTICE](NOTICE).

## License

This project is licensed under the Apache License, Version 2.0. It permits commercial use, modification, and distribution, including closed-source applications, subject to its terms. It does not grant general rights to use the project's name or logo for endorsement. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
