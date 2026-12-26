# Testing and Quality Strategy

> **Status:** quality policy for the experimental workspace. Configured CI checks have not yet completed successfully on the current main commit; see [Stage A Runtime Status](STAGE_A_RUNTIME_STATUS.md).

## 1. Quality priorities

Order of priority:
1. Authoritative data correctness and save safety.
2. Deterministic behavior within the documented scope.
3. Clear errors and recoverable failure handling.
4. Bounded resource use and stable long-duration behavior.
5. Performance and throughput.
6. Convenience and tooling polish.

Performance improvements must not violate data integrity, permissions, or minimum simulation correctness.

## 2. Test layers

### Unit tests
Test pure logic and small components:
- ID allocation and exhaustion behavior.
- World lifecycle transitions.
- Component schema validation.
- Query matching and mutation rules.
- Tick arithmetic and pause semantics.
- Event ordering and same-tick scheduling limits.
- Seed/stream derivation and version checks.
- Save envelope parsing and integrity validation.
- Module dependency graph validation.

### Integration tests
Test behavior across crates and public boundaries:
- Independent world instances.
- Create/query/update entities and components.
- Advance time and process events.
- Save, close, reload, and continue.
- Failed save preserves the previous save.
- Failed load/migration does not replace the active world.
- Invalid module graph fails without partial activation.

### Determinism tests
- Use fixed seeds, fixtures, inputs, and version metadata.
- Compare canonical state summaries or stable hashes.
- Run repeat tests to detect accidental global randomness or order dependence.
- Scope claims to the documented platform/build contract.
- Do not use unstable iteration order as an implicit contract.

### Failure-injection tests
Simulate:
- Truncated or malformed save data.
- Unsupported save version.
- Missing required module.
- Cyclic dependency.
- Duplicate entity ID.
- Invalid next-ID allocator state.
- Event handler failure.
- Interrupted save before replacement.
- Insufficient storage or write failure where the test environment supports it.

The expected result is a clear error and preservation of the last known-good data.

### Benchmarks and soak tests
Measure representative workloads only:
- Entity creation and iteration.
- Component query and update.
- Event queue processing.
- Snapshot creation and save/load.
- Memory growth over repeated world advances.
- Bounded long-duration operation.

Record warm-up, workload, seed, build mode, device, OS, memory, commit, and duration. Report median and tail latency where meaningful. Do not turn one machine's benchmark into a universal guarantee.

## 3. CI quality gates

Initial CI should run:
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo doc --workspace --no-deps` (with warnings treated consistently)
- Dependency/license inventory as a review step.

Run CI on macOS and Linux initially. Add Windows once filesystem replacement and recovery behavior are ready to validate. Browser/WASM CI belongs to a later target milestone.

## 4. Test data and determinism

- Store small deterministic fixtures in the repository.
- Large generated datasets should be reproducible from a script/seed, not committed without reason.
- Record fixture schema versions.
- Keep test RNG streams independent from production global state.
- Tests must not depend on current wall-clock time, network access, user home paths, or external services unless explicitly marked integration tests.

## 5. Resource and performance policy

- Start with correctness; measure before optimizing.
- Keep queues, pools, and caches bounded.
- Distinguish resident authoritative data from evictable derived caches.
- Record memory peaks and growth over time.
- Use release builds for performance benchmarks.
- Do not set hard NPC-count targets before the simulation workload is defined.
- The M1 16 GB machine is a reference test device, not a minimum hardware promise.

## 6. Security and dependency hygiene

- No secrets or user world data in CI logs.
- Third-party module execution is out of scope until a threat model and capability model exist.
- Review dependency licenses before adding them.
- Keep dependency versions reproducible through the lockfile.
- Treat imported saves, module manifests, and external assets as untrusted input.
- Validate lengths, counts, versions, and resource limits before allocation or processing.
- Avoid panic-based handling of malformed user data in release paths.

## 7. Release readiness

Before any developer preview:
- Stage A acceptance tests pass.
- Clean checkout build and test instructions are verified.
- Save format/version policy is documented.
- Known limitations and supported targets are explicit.
- License and third-party notices are resolved.
- Security and contribution policies are usable.
