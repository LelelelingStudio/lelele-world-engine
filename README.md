# Lelele World Engine

**Lelele World Engine (LWE)** is an experimental, local-first world-simulation core. It explores reusable foundations for world state, entities, logical time, events, and persistence.

> **Project status: early implementation.** The repository contains a small Rust workspace and an initial runtime baseline. It is not a finished engine, stable SDK, game framework, or production-ready simulation platform. APIs and save formats may change.

## What exists today

- `lwe-core`: basic world lifecycle, world-local monotonic entity IDs, integer logical ticks, and an in-memory ordered event queue.
- `lwe-storage`: an initial versioned JSON save envelope and load validation.
- `lwe-cli`: a minimal developer demonstration.
- GitHub Actions workflow for formatting, linting, and tests. The first recorded run failed during checkout, before Rust checks ran; CI is not yet verified.

See [Stage A Runtime Status](docs/STAGE_A_RUNTIME_STATUS.md) for exact implementation limits.

## Immediate goal

Complete one small, reliable vertical slice: create a world; create and query entities/components; advance time and process a traceable event; save, close, reload, validate, and continue; test normal and failure paths; and measure basic resource use.

The current code does **not** yet implement all of these steps. See [MVP acceptance criteria](docs/MVP_PRODUCT_DEFINITION.md) and the [implementation plan](docs/STAGE_A_IMPLEMENTATION_PLAN.md).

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
```

These commands describe the current workspace workflow; they are not a claim that CI has passed.

## Attribution

Lelele World Engine is developed by **Leleleling Studio (了了了岭工作室)**. Applications built with LWE are encouraged to visibly credit “Powered by Lelele World Engine” and “Made with Leleleling Studio”. The current Apache-2.0 license does not mandate a startup splash screen; see [LICENSE](LICENSE) and [NOTICE](NOTICE).

## License

This project is licensed under the Apache License, Version 2.0. It permits commercial use, modification, and distribution, including closed-source applications, subject to its terms. It does not grant general rights to use the project's name or logo for endorsement. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
