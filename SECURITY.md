# Security Policy

## Project status

LWE is currently in the design stage. There may not yet be a released runtime or supported security response service. This policy establishes how security concerns should be handled as implementation begins.

## What to report

Please report suspected vulnerabilities involving:
- Unauthorized access to world data, files, or capabilities.
- Module isolation, permission, or sandbox boundaries.
- Save-file parsing, migration, integrity, or recovery.
- Multiplayer authority, authentication, or trust validation.
- Dependency or build/release supply-chain risks.
- Exposure of credentials, private data, or sensitive diagnostics.

## How to report

**Do not publish vulnerability details, credentials, proof-of-concept exploit code, or affected private data in a public issue.**

If GitHub private vulnerability reporting is enabled for this repository, use that feature. Otherwise, contact the repository owner through the GitHub profile or another private channel already provided by the project maintainers. Do not assume that a public issue is a private report.

Include, where safe:
- A concise description and affected component.
- The version or commit, if known.
- Preconditions and impact.
- A minimal reproduction description that does not expose real user data.
- Any suggested mitigation.

## Response expectations

The project is in an early stage and does not yet promise a fixed response-time SLA. Maintainers should acknowledge reports when practical, assess severity and affected versions, coordinate a fix, and avoid publishing sensitive details before a mitigation is available.

Do not test against systems, accounts, or data that you do not own or have explicit permission to assess.

## Release security baseline

Before a public runtime release, the project should establish:
- A supported-version policy.
- Dependency and build provenance review.
- Secret scanning and protection where available.
- Security-focused tests for parsers, persistence, modules, and network boundaries.
- A documented vulnerability disclosure and release process.
