# Project Governance

> Status: provisional governance for the design stage. This document describes the current decision process; it does not create a formal foundation, elected council, or legal entity.

## 1. Project stewardship

The project is currently maintained by the repository owner and designated maintainers. Maintainers are responsible for:
- Protecting the project's stated purpose and MVP scope.
- Reviewing changes for correctness, clarity, compatibility, and safety.
- Maintaining the architecture, roadmap, and decision records.
- Managing releases and repository permissions.
- Responding to security reports and community conduct concerns.

The project may adopt a broader governance model if the contributor community and maintenance workload justify it.

## 2. Decision categories

### Routine changes
Examples: typo fixes, link repairs, wording clarification, and documentation formatting. These may be accepted by a maintainer after ordinary review.

### Design changes
Examples: subsystem boundaries, API contracts, module lifecycle, data ownership, and simulation semantics. These require a written rationale, impact analysis, affected-document updates, and maintainer approval.

### High-impact decisions
Examples: license selection, save-format compatibility policy, security boundaries, permission model, public release commitments, and breaking API changes. These require an explicit decision record and maintainer approval before implementation or release.

## 3. How proposals are evaluated

A proposal should explain:
1. The problem and intended users.
2. Alternatives considered.
3. Effects on MVP scope and long-term architecture.
4. Data ownership, security, compatibility, and migration implications.
5. CPU, memory, storage, network, and maintenance costs where relevant.
6. How the proposal can be tested or validated.
7. What happens if the proposal fails or is later replaced.

Maintainers should record accepted decisions in the relevant document and in docs/DECISIONS.md. Rejected or superseded proposals may be summarized to preserve context.

## 4. Review and conflicts

- Review should focus on the change, not the contributor.
- Significant changes should receive review from someone other than the author when the project has enough active maintainers to do so.
- If reviewers disagree, maintainers should document the competing requirements and rationale for the final decision.
- Security-sensitive details should be handled privately.
- A maintainer may request revisions or decline changes that conflict with project scope, safety, quality, or licensing requirements.

## 5. Releases and compatibility

A release must identify its version, supported platforms, known limitations, license notices, and compatibility expectations. Design proposals are not release commitments. Breaking changes to public APIs or save formats require an explicit migration and compatibility policy.

## 6. Changes to this governance document

Governance changes require maintainer approval and should be recorded with a rationale. This provisional policy may be replaced as the project matures.
