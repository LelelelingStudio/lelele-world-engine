# Internal Development Automation

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. Status and scope

**LDAI — Lelele Development Automation Infrastructure** is an internal development toolset for building and maintaining LWE.

It is not currently a standalone public product, not part of normal game runtime packages, and not a commitment to publish a separate open-source project. Its future distribution status may be reconsidered explicitly.

The first goal is to reduce repetitive work and AI usage, not to create an autonomous software engineer.

## 2. Local-first operating principle

LDAI should work locally without requiring a hosted service or an online language model for routine tasks. External AI may be used optionally for difficult work, but the development workflow must retain useful functionality when offline or when no AI quota is available.

No model download or model training is required for the first version.

## 3. Three capability layers

### 3.1 Deterministic development tools

This is the first implementation priority and must not require AI:
- Project and module scaffolding from versioned templates.
- Manifest and dependency validation.
- Code formatting and static checks through selected toolchains.
- Test discovery and execution.
- API/schema consistency checks.
- Generated documentation and project indexes.
- Safe, rule-based migrations and repetitive edits.
- Build orchestration and diagnostic summaries.

Where mature external tools already solve a problem reliably, LDAI should integrate them rather than recreate them.

### 3.2 Structured code intelligence

A future local subsystem may parse source code into syntax trees or other structured representations, index symbols and interfaces, retrieve relevant project specifications, classify diagnostics, and propose constrained edits.

It should use deterministic parsers and project metadata wherever possible. It must not pretend that pattern matching is equivalent to understanding arbitrary programs.

### 3.3 Optional self-trained code model

A small LWE-specific code model may be investigated only after the deterministic toolchain and a verified task corpus exist.

Potential tasks include:
- Code completion within known LWE interfaces.
- Classification of common compiler/test errors.
- Small, bounded code transformations.
- Retrieval-assisted explanation of project APIs.
- Suggesting boilerplate that is subsequently checked by tools.

A small model is not assumed to have general programming competence. Model size targets must be established through measured quality, latency, memory, and hardware tests rather than an arbitrary file-size promise.

## 4. Learning from validated work

LDAI may accumulate reusable engineering knowledge:
- Approved templates and examples.
- Architecture and API specifications.
- Verified test cases.
- Known error patterns and validated fixes.
- Build and compatibility rules.
- Human-approved task outcomes.

Only reviewed, license-compatible, provenance-tracked examples should enter a future training corpus. Failed attempts, unreviewed generated code, secrets, credentials, and personal data must be excluded. Training data must retain source and license provenance.

## 5. Task execution and permissions

Every automated task declares its scope, expected outputs, and risk level.

- **Low risk:** read-only inspection, formatting, template generation, deterministic checks, and tests may run automatically.
- **Bounded write:** generated files or narrow mechanical edits may run automatically inside an approved workspace after a recoverable snapshot.
- **High risk:** core architecture changes, save-schema migrations, permission/security changes, license changes, destructive operations, and broad refactors require explicit human approval.

The executor should:
1. Explain or record the intended change.
2. Restrict writes to an allowlisted scope.
3. Create a Git checkpoint or recoverable backup.
4. Apply the change.
5. Run relevant tests and validation.
6. Report changed files and results.
7. Roll back its own uncommitted changes when validation fails, where safe.

It must not silently rewrite history, delete user data, expose secrets, or make irreversible external changes.

## 6. Architecture boundaries

LDAI is separate from the LWE runtime and should be independently installable for internal developers. It may consume LWE manifests, API schemas, source indexes, test interfaces, and build tools. It must not become a dependency of released games or the simulation core.

A future command-line interface may expose tasks such as project inspection, module creation, dependency validation, test execution, and controlled repair. Command names and implementation language remain undecided.

## 7. Initial implementation sequence

1. Define machine-readable module/API specifications.
2. Build a deterministic project and module generator.
3. Add dependency and manifest validation.
4. Add test/build orchestration and structured diagnostics.
5. Add source indexing and syntax-aware analysis.
6. Add safe task execution and recovery.
7. Evaluate whether a small local model provides measurable benefit.
8. Only then consider collecting a training corpus and training a specialized model.

## 8. Non-goals for the first version

- No mandatory downloaded language model.
- No requirement to train a model before LWE implementation.
- No autonomous unrestricted repository write access.
- No separate public LDAI release.
- No assumption that a tiny model can replace a compiler, test suite, or experienced review.
