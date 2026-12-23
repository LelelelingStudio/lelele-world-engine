# Lelele World Engine

**Lelele World Engine (LWE)** is a reusable world-simulation core for developers who want to build different games and simulations on shared foundations for worlds, entities, time, events, data, and persistence.

> **Project status: early implementation.** The repository contains design specifications and the first executable Rust workspace baseline. The runtime is experimental; its API and save format are not stable.

## First executable milestone

The local-first, headless 2D Core is being developed as a small vertical slice:
- World lifecycle and independent world instances.
- Stable entity identity and component contracts.
- Integer logical time and ordered events.
- Validated local save/load.
- Built-in module descriptors and diagnostics.
- Automated tests and measured resource usage.

The current implementation is deliberately incomplete. See [Stage A Runtime Status](docs/STAGE_A_RUNTIME_STATUS.md), [MVP Product Definition](docs/MVP_PRODUCT_DEFINITION.md), and [Stage A Implementation Plan](docs/STAGE_A_IMPLEMENTATION_PLAN.md).

## Workspace

- `lwe-core`: world lifecycle, IDs, ticks, and event primitives.
- `lwe-storage`: versioned local save/load.
- `lwe-cli`: minimal runnable demonstration.

Run:

```sh
cargo test --workspace
cargo run -p lwe-cli
```

## Attribution

Lelele World Engine is developed by **Leleleling Studio (了了了岭工作室)**. Applications built with LWE are encouraged to visibly credit “Powered by Lelele World Engine” and “Made with Leleleling Studio”. The current Apache-2.0 license does not mandate a startup splash screen; see [LICENSE](LICENSE) and [NOTICE](NOTICE).

## License

This project is licensed under the Apache License, Version 2.0. It permits commercial use, modification, and distribution, including closed-source applications, subject to its terms. The license does not grant general rights to use the project's name or logo for endorsement. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
