# Contributing

Thank you for considering a contribution to Lelele World Engine.

Before proposing a new subsystem, abstraction, crate, or dependency, read [Project Principles](docs/PROJECT_PRINCIPLES.md). Prefer a small reproducible issue and a tested vertical slice over broad speculative architecture.

## 1. Current project status

LWE is an early experimental Rust workspace. It has a small runtime baseline, but it is not a stable SDK or production-ready engine. The current implementation status is documented in [Stage A Runtime Status](docs/STAGE_A_RUNTIME_STATUS.md).

Useful contributions include:
- Reproducible bug reports.
- Tests for existing behavior and failure cases.
- Small implementation changes that advance Stage A.
- Documentation corrections based on actual code.
- Dependency/library comparisons backed by a representative workload.

## 2. Before starting

- Read the [README](README.md), [Project Principles](docs/PROJECT_PRINCIPLES.md), [MVP Product Definition](docs/MVP_PRODUCT_DEFINITION.md), and [Glossary](docs/GLOSSARY.md).
- Check existing code, documentation, issues, and recent commits.
- For a substantial change, explain the problem and proposed smallest solution before adding a new abstraction.
- Do not assume a planned subsystem, public API, or directory structure has already been approved for implementation.

## 3. Development checks

Run the relevant checks from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

For runtime changes, also run the CLI example where relevant:

```sh
cargo run -p lwe-cli
```

Report the exact commands and results. If a check cannot be run, say so explicitly.

## 4. Change expectations

A contribution should:
- Solve a specific problem with the smallest reasonable change.
- Preserve authoritative data and fail safely on invalid input.
- Include tests for normal behavior and relevant failure paths.
- Avoid unnecessary dependencies and broad refactors.
- Keep public interfaces provisional until explicitly stabilized.
- Update documentation when behavior changes.
- Avoid unsupported performance, compatibility, or platform claims.

## 5. Evidence and status language

Use precise terms:
- **Implemented:** code exists in the default branch.
- **Tested:** tests exercise the behavior.
- **CI-verified:** relevant CI checks completed successfully on the stated commit and target.
- **Measured:** reproducible measurements include workload and environment.
- **Proposed / Deferred / Open:** not implemented or not currently committed.

A generated implementation or successful compile alone is not evidence that a feature is complete. A CI job that was skipped or failed before checks ran is not a CI pass.

## 6. Dependencies and licensing

Review a dependency's maintenance status, license, platform support, and resource cost before adding it. Do not copy code or assets without confirming compatible rights. Preserve the repository's Apache-2.0 license and NOTICE unless maintainers explicitly approve a change.

## 7. Scope and review

The current implementation priority is the Stage A vertical slice. 3D, advanced simulation domains, AI models, multiplayer, distributed computing, dynamic third-party modules, marketplaces, editors, and distribution services are deferred research topics.

Changes affecting architecture, save schemas, security, permissions, licensing, or destructive data operations require explicit maintainer review.
