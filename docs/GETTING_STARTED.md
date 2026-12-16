# Getting Started

> **Current status: design stage.** LWE does not yet provide a runnable engine release, package, installer, or supported build command. This page is an orientation guide—not a claim that a prototype can already be executed.

## 1. Understand the project

Lelele World Engine (LWE) is a reusable world-simulation core. It is intended to let developers build different games and simulations using shared world, entity, time, event, data, and persistence foundations.

The first implementation target is a local 2D Core Runtime. A small fictional city/district is the proving-ground scenario planned after the foundational runtime is available.

## 2. Choose your reading path

### If you are evaluating LWE
1. Read [Project Overview](PROJECT_OVERVIEW.md).
2. Read [MVP Product Definition](MVP_PRODUCT_DEFINITION.md).
3. Review [Architecture](ARCHITECTURE.md).
4. Check [Roadmap](ROADMAP.md) for planned implementation stages.

### If you are a prospective engine contributor
1. Read [MVP Product Definition](MVP_PRODUCT_DEFINITION.md).
2. Read [Core Runtime Engine Contracts](CORE_RUNTIME_ENGINES.md).
3. Read [Runtime and Module Architecture](RUNTIME_AND_MODULE_ARCHITECTURE.md).
4. Read [Glossary](GLOSSARY.md) when an abbreviation is unfamiliar.
5. Read the repository [Contributing Guide](../CONTRIBUTING.md).

### If you are planning a game or simulation
1. Read [Project Overview](PROJECT_OVERVIEW.md).
2. Read [Module System](MODULE_SYSTEM.md).
3. Review the relevant simulation/domain documents.
4. Treat all proposed APIs and module formats as provisional until an implementation contract is published.

## 3. What you can do today

At this stage, you can:
- Review and discuss the architecture and product scope.
- Identify contradictions, missing requirements, or unclear terminology.
- Propose changes to design documents through the contribution process.
- Help define test scenarios and measurable acceptance criteria.

You cannot yet:
- Install or launch an LWE runtime.
- Create a world through a supported API.
- Build a game against a stable LWE SDK.
- Load third-party runtime modules into an implemented engine.

Do not copy example commands from unrelated projects and assume they work for LWE.

## 4. What the first runnable developer path is intended to look like

Once the Stage A Core MVP exists, the documented quick-start path should demonstrate:

1. Install the supported toolchain for the selected release.
2. Build the smallest supported LWE target.
3. Create a minimal world configuration.
4. Start a world instance.
5. Create an entity and attach a component.
6. Advance world time and process one test event.
7. Save and reload the world.
8. Run the automated validation tests.

Exact commands, code samples, dependency versions, and platform support will be added only after they are verified against a real implementation.

## 5. Supported platforms and requirements

No official platform support matrix or minimum hardware specification has been validated yet. Apple Silicon macOS with 16 GB unified memory is an initial development reference, not a promise that every future build will run within a particular memory or performance budget.

Rust with Cargo is the proposed Stage A baseline, subject to the validation gate. The final dependency set, ECS implementation, long-term save representation, and browser build technology remain open. See [Technical Baseline](TECHNICAL_BASELINE.md) and [Decisions and Open Questions](DECISIONS.md).

## 6. Where to report unclear documentation

Use the repository's issue tracker when available, or follow [Contributing](../CONTRIBUTING.md) to propose a documentation correction. Do not publish security-sensitive details in a public issue; see [Security Policy](../SECURITY.md).
