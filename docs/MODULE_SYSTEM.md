# Module System

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. Three-level model

LWE uses a three-level modular structure.

| Level | Name | Purpose |
|---|---|---|
| 1 | Core runtime | Essential services shared by every game |
| 2 | Domain systems | Optional reusable simulation domains |
| 3 | Feature modules | Small independent capabilities |

Each game composes its own configuration from these levels. These three levels describe **capability composition**, not the full runtime dependency stack. The separate runtime dependency view is Platform Adaptation → Core Runtime → Shared Simulation Services → Optional Domain Systems → Game/Application; Presentation is a separate consumer. See [Architecture](ARCHITECTURE.md) for the distinction. Fixed minimum counts are not runtime requirements.

## 2. Independence and reuse

Modules should be independently maintained and, where practical, independently published in their own repositories. Developers should be able to fork a module, adapt it, and integrate their version into a game.

A module should not require unrelated modules unless those dependencies are explicitly declared.

## 3. Module lifecycle

The module framework should support:

- Discovering and listing available modules.
- Enabling and disabling modules per game/world configuration.
- Replacing a module with a compatible alternative.
- Extending a shared module without modifying its original source.
- Versioning and compatibility checks.
- Declaring required, optional, and conflicting dependencies.
- Validating configuration and data migrations.
- Recording module identity and version in save metadata.

Disabling a module that owns persisted data requires a defined policy. The system must not silently delete or reinterpret that data.

## 4. Shared base plus game-specific extensions

A shared feature can provide common behavior while a game adds its own rules through extension points.

Example: a shared age/lifecycle module can provide age tracking and lifecycle events. A modern-life game may add retirement rules; a cultivation game may add fictional lifespan and stage-related rules. These extensions should not force the shared base module to become genre-specific.

## 5. Module manifest

A future module manifest should describe at least:

- Stable module ID and display name.
- Version and supported LWE API/core versions.
- Level (domain system or feature module).
- Dependencies and conflicts.
- Data schemas and migrations.
- Exposed interfaces/events.
- Required permissions/capabilities.
- License and attribution information.
- Supported languages for user-facing text.

Exact manifest format is undecided.

## 6. Repository and contribution model

The intended ecosystem is open to third-party developers. Documentation should explain how to fork, modify, test, version, and integrate modules. Compatibility and license obligations must be visible before a module is installed or redistributed.

The core repository and individual module repositories should remain separate where that improves independent reuse and release management.

## 7. Safety and trust boundaries

Modules are executable extensions and should not automatically receive unrestricted access to files, network, world administration, or player data. A capability/permission model and clear trust boundary are required before third-party modules can be loaded safely.

The exact sandboxing strategy is an open technical decision.
