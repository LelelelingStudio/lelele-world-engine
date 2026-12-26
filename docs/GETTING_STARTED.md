# Getting Started

> **Current status:** LWE has an experimental Rust workspace, not a packaged engine release or stable SDK. These instructions are for contributors working from source.

## 1. Understand the project

LWE is an experimental, local-first world-simulation core. The immediate goal is to validate a small set of reusable foundations—not to build every planned subsystem at once.

Read [Project Principles](PROJECT_PRINCIPLES.md) first. They define project scope, evidence standards, and deliberately deferred work.

## 2. What exists now

- `lwe-core`: basic world lifecycle, world-local monotonic entity ID allocation, integer logical ticks, and an in-memory event queue.
- `lwe-storage`: an initial versioned JSON save envelope and load validation.
- `lwe-cli`: a minimal demonstration.
- A Rust 2021 Cargo workspace using `serde` and `serde_json`.

Component schemas/storage, system scheduling, event persistence and tick integration, built-in module descriptors, production-grade recovery, and performance baselines are not complete. See [Stage A Runtime Status](STAGE_A_RUNTIME_STATUS.md).

## 3. Build and run

Prerequisite: Rust stable and Cargo. The repository pins its intended toolchain in `rust-toolchain.toml`.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p lwe-cli
```

If a command fails, capture the full output, operating system, `rustc --version`, and commit hash. Do not assume a failed command means the documented behavior is implemented.

## 4. Contributor reading path

1. [Project Principles](PROJECT_PRINCIPLES.md)
2. [MVP Product Definition](MVP_PRODUCT_DEFINITION.md)
3. [Stage A Runtime Status](STAGE_A_RUNTIME_STATUS.md)
4. [Stage A Implementation Plan](STAGE_A_IMPLEMENTATION_PLAN.md)
5. [Technical Baseline](TECHNICAL_BASELINE.md)
6. [Core Data Contracts](CORE_DATA_CONTRACTS.md)
7. [Testing and Quality](TESTING_AND_QUALITY.md)
8. [Contributing Guide](../CONTRIBUTING.md)

## 5. Not available yet

LWE does not provide a stable SDK, production-ready save compatibility, complete component/system implementation, dynamic third-party plugin loading, renderer, editor, launcher, validated performance target, minimum hardware specification, release package, or installer.

Long-term design documents describe possibilities and research topics. They are not promises that those features are implemented or scheduled.

## 6. Platforms and hardware

No formal platform support matrix or minimum hardware requirement has been established. Apple Silicon macOS with 16 GB unified memory is an initial development reference, not a guarantee or minimum. The current CI workflow targets Ubuntu, but its first recorded run failed before checkout completed; successful platform validation is outstanding.

## 7. Reporting problems

Use the repository issue tracker for reproducible bugs and documentation corrections. Include commands, expected/actual behavior, logs, platform, and commit. Do not publish credentials, private world saves, or security-sensitive details; see [Security Policy](../SECURITY.md).
