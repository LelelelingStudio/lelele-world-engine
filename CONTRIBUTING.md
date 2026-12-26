# Contributing

Before proposing a new subsystem, abstraction, crate, or dependency, read [Project Principles](docs/PROJECT_PRINCIPLES.md). Prefer a small reproducible issue and a tested vertical slice over broad speculative architecture. to Lelele World Engine

Thank you for considering a contribution.

> **Project status:** LWE is currently in the architecture and product-design stage. Documentation and design review are the most useful contribution types today. The implementation language, final license, and build/test workflow have not yet been selected.

## 1. Before starting

- Read the [README](README.md), [MVP Product Definition](docs/MVP_PRODUCT_DEFINITION.md), and [Glossary](docs/GLOSSARY.md).
- Check existing documentation and open issues/discussions for related work.
- For substantial architecture changes, discuss the proposal before preparing a large patch.
- Do not assume a proposed subsystem or API is implemented.

## 2. Contributions currently welcome

- Fix factual errors, broken links, contradictions, and unclear explanations.
- Improve Chinese/English terminology consistency.
- Add missing requirements, test cases, diagrams described in text, or failure scenarios.
- Review architecture boundaries and identify measurable risks.
- Improve the MVP acceptance criteria without expanding the MVP indiscriminately.

Code contributions may be proposed, but cannot be reliably built or tested until the project publishes a selected toolchain and implementation workflow. Ask for alignment before investing in code that depends on undecided architecture.

## 3. Documentation standards

- Use English for canonical filenames, identifiers, and primary technical terms; add Simplified Chinese explanations where useful.
- Prefer plain language and define an abbreviation on first use.
- Separate confirmed direction, proposal, open question, and implemented behavior.
- Do not describe an unimplemented feature as available.
- Include rationale, ownership boundaries, failure behavior, and compatibility implications for architectural proposals.
- Do not add arbitrary performance numbers. Provide a reproducible test method and label results with device/build details.
- Preserve existing decisions and explain superseding changes rather than silently erasing important history.

## 4. Change process

For a contribution:
1. Open or identify an issue/discussion for non-trivial changes.
2. Keep the change focused and explain the problem it solves.
3. Update related documents and glossary entries together.
4. Include tests or validation steps when code exists.
5. Describe behavior changes, compatibility impact, and unresolved questions.
6. Submit a pull request against the default branch when external collaboration is enabled.

Small typo or documentation corrections may be handled with a focused change. Large architecture, persistence, security, licensing, or compatibility changes require explicit maintainer review.

## 5. Pull request checklist

- [ ] The change has a clear purpose and bounded scope.
- [ ] Related docs and glossary entries are updated.
- [ ] Proposed and implemented behavior are clearly distinguished.
- [ ] No unverified performance or compatibility guarantees were added.
- [ ] Tests or manual validation are described where applicable.
- [ ] License and third-party attribution implications are disclosed.
- [ ] No secrets, private data, or unrelated generated files are included.

## 6. License and contribution terms

The repository's final software license and contribution terms have not yet been selected. Until those are published, do not assume that a particular open-source license applies to all files or that a contribution can be relicensed automatically.

Before accepting substantial third-party code contributions or publishing a release, maintainers must select and publish a license policy, preserve third-party notices, and clarify the terms under which contributions are accepted.

## 7. Community expectations and security

Follow the [Code of Conduct](CODE_OF_CONDUCT.md). Do not disclose security vulnerabilities, credentials, private data, or exploit details in public issues. Follow the [Security Policy](SECURITY.md) for responsible reporting.


## Evidence in contributions

Describe changes using precise status language: implemented, tested, CI-verified, or measured. State what commands were actually run and on which platform. A generated implementation or successful compile alone is not evidence that a feature is complete. Do not claim CI success when a job was skipped or failed before checks ran.
