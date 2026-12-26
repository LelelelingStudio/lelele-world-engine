# User Experience and Developer Tooling

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

> Status: UX design proposal. No player UI, editor, inspector, or launcher is implemented by this document.

## 1. Design objective

LWE's internal architecture may be complex, but that complexity must not be pushed onto every user. Each interface should expose only the concepts and operations needed by its audience.

The simulation Core Runtime must remain usable without a graphical interface. UI and inspection tools are consumers of documented runtime contracts, not owners of authoritative world state.

## 2. Three interface audiences

### 2.1 Player Interface

Audience: people playing a game built with LWE.

Should focus on:
- The game world and player actions.
- World status that matters to gameplay.
- Save/load status and clear recovery choices.
- Simulation pause and speed controls where the game exposes them.
- Accessibility, language, audio, display, and input settings.
- Clear explanations of errors without exposing internal engine jargon.

Should not expose by default:
- Worker pools, task graphs, ECS storage layouts, transaction IDs, raw memory counters, module capability tokens, or internal engine names.
- Destructive data-repair operations.
- Developer-only commands.

A game owns its visual identity and player experience. LWE may provide reusable contracts and optional UI components, but must not force every game to use one visual style.

### 2.2 Developer Interface

Audience: game and simulation developers integrating LWE.

Potential tools:
- World and entity browser.
- Component/schema inspection.
- System and module status.
- World clock and event timeline.
- Query plan/explain view.
- Long-task progress and cancellation.
- Save/load validation results.
- Resource usage overview.
- Localization and input/accessibility preview.

Developer tools should make data ownership visible. Inspection is read-only by default. Any state-changing action must go through validated commands and display its effect before commit where practical.

### 2.3 Core Inspector

Audience: LWE core developers and authorized maintainers.

Potential tools:
- Engine lifecycle and dependency health.
- Worker queues, task dependencies, and scheduling.
- Memory budgets, cache state, and memory pressure.
- Storage generations, save journals, and integrity checks.
- Communication traces, subscriptions, and transaction outcomes.
- Module capabilities and permission decisions.
- CPU, memory, storage I/O, and other measured resource metrics.
- Profiling, logs, traces, and diagnostic export.

Core Inspector is an advanced diagnostic tool, not a player feature. Sensitive values and private world data must be filtered according to permissions.

## 3. Shared interaction rules

- Keep the default path simple; reveal advanced detail progressively.
- Use ordinary language for user-facing labels and errors.
- Explain the consequence of an operation before a potentially destructive action.
- Provide cancel and recovery options where they are safe.
- Do not display fake progress percentages. Use phases, completed counts, or indeterminate progress when total work is unknown.
- Distinguish loading/unloading from deletion of authoritative data.
- Distinguish a successful request from a committed state change.
- Preserve the last known-good save during save, migration, and recovery operations.
- Do not make a graphical interface mandatory for headless or automated execution.

## 4. Error communication

A user-facing error should normally contain:
1. A short summary of what failed.
2. The affected world, save, module, or operation when safe to disclose.
3. Whether the original data is still safe.
4. A recommended safe next action.
5. A reference ID for diagnostics, when available.

Advanced details may include an error code, trace ID, logs, and a diagnostic report. Raw stack traces and private data should not be shown to ordinary players by default.

Errors must not claim that a save, migration, transaction, or module activation succeeded until the relevant owner confirms the commit.

## 5. Localization and accessibility

The initial language targets are Simplified Chinese and English.

The design should support:
- Operating-system language detection with an explicit in-app override.
- A documented fallback language when a translation is missing.
- Externalized UI strings rather than hard-coded text.
- Locale-aware dates, numbers, units, and formatting.
- Keyboard navigation and visible focus.
- Screen-reader labels and semantic controls.
- Text scaling and sufficient contrast.
- Reduced-motion preferences where animation is used.

Localization must not alter simulation data, identifiers, save compatibility, or deterministic behavior.

## 6. Diagnostic and privacy boundaries

- Player interfaces receive only the information required by the game.
- Developer tools require an appropriate development/debug capability.
- Core Inspector requires maintainer-level authorization.
- Diagnostic exports should be previewable and redact credentials, tokens, private paths, and unrelated personal data.
- World data should not be uploaded to a remote service by default.
- Any optional telemetry or cloud diagnostics require clear disclosure and user control.

## 7. Implementation order

1. Establish UI-independent runtime contracts and useful structured diagnostics.
2. Provide a minimal developer-facing inspection path for the first Core MVP.
3. Add reusable player-facing contracts/components only where a game needs them.
4. Expand Core Inspector as the number of engines and failure modes grows.
5. Validate usability with people unfamiliar with LWE terminology.

The first MVP does not require a full visual editor, launcher, or marketplace. A small, clear developer inspection path is sufficient to validate the core.
