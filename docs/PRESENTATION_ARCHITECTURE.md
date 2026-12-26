# Presentation Architecture

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. Purpose and boundary

LWE separates authoritative world simulation from presentation. Rendering, animation, audio, and user interface consume simulation state and send user input or commands through documented interfaces. They must not become the source of truth for world state.

A game may use different presentation implementations without changing the underlying simulation rules or save identity.

## 2. Independent 2D and 3D targets

The long-term architecture has independently buildable and distributable 2D and 3D presentation/runtime targets.

- A 2D game must not be forced to include a 3D renderer or 3D presentation runtime.
- A 3D game may use 3D presentation capabilities without requiring every 2D-only subsystem.
- Shared source libraries, resource contracts, asset metadata, input abstractions, diagnostics, and simulation interfaces may be reused where practical.
- Dimension-specific rendering, camera, lighting, materials, animation evaluation, and spatial presentation may have separate implementations.
- Shared interfaces do not imply a single combined runtime package.

The 2D-first development sequence remains unchanged: establish the 2D implementation and validate it with a 2D Earth simulation, then develop the independent 3D target.

## 3. Rendering — LRI

**LRI — Lelele Rendering Infrastructure** is the proposed rendering boundary.

Responsibilities:
- Render-world extraction from simulation state.
- Cameras, viewports, layers, visibility, and render ordering.
- 2D sprites, tilemaps, vector/shape primitives, and effects.
- 3D meshes, materials, lighting, cameras, and effects.
- Resource references, asset lifetime, and render-resource caching.
- Level of Detail (LOD) and presentation-side streaming integration.
- GPU capability detection and quality adaptation.
- Debug visualization and render diagnostics.

Rendering must not directly author authoritative simulation state. Interactions that change the world must be sent through simulation commands or validated events.

## 4. Graphics backend interface

LWE will define a **unified Graphics Backend Interface (GBI)** between renderer implementations and concrete graphics APIs.

The interface should:
- Keep renderer/game-facing drawing contracts independent of a specific graphics API.
- Allow multiple backend implementations for a renderer target.
- Detect supported device, operating-system, driver, and API capabilities.
- Select a compatible backend using explicit preference and capability rules.
- Support a safe fallback path when the preferred backend is unavailable.
- Allow third-party backend implementations through documented extension contracts.
- Keep graphics backend selection out of authoritative simulation and save semantics.

The 2D and 3D targets may support different backend sets. A game does not need to bundle every backend, and changing the backend must not change world simulation rules, entity identity, or save data.

Potential APIs for evaluation include Vulkan, Direct3D, Metal, OpenGL, WebGPU, and WebGL. This is a candidate list, not a commitment to implement all of them. The actual support matrix, minimum versions, driver requirements, renderer compatibility, and fallback order must be established through platform prototypes and maintenance-cost evaluation.

The GBI is an abstraction boundary, not a promise that every API has identical capabilities or performance. Backend capability differences must be surfaced explicitly so renderers can use supported features or a defined fallback.

## 5. Animation — LANI

**LANI — Lelele Animation Infrastructure** is the proposed animation boundary. The short name is selected to avoid confusion with **LIAI** (intelligence infrastructure).

Responsibilities:
- 2D sprite and skeletal animation.
- 3D skeletal, transform, and blend animation.
- Animation state machines and transition rules.
- Animation events and synchronization markers.
- Retargeting and reusable animation definitions where supported.
- Animation evaluation budgets and level-of-detail policies.

Animation is presentation by default. If an animation represents a meaningful world action, its authoritative start/result must be driven by simulation state or validated events, not by a visual clip alone.

## 6. Audio — LASI

**LASI — Lelele Audio System Infrastructure** is the proposed shared audio boundary.

Responsibilities:
- Sound-effect and music playback interfaces.
- Spatial audio where supported.
- Audio buses, mixing, volume, and output-device management.
- Streaming, caching, and asset lifetime.
- Event-driven audio cues.
- Accessibility options and runtime capability adaptation.

The audio API should be reusable by both 2D and 3D games. Spatialization quality may differ by runtime and device.

## 7. User interface and input

A shared UI/input contract should provide:
- Input actions and device abstraction.
- Focus, navigation, and accessibility semantics.
- Windows, panels, menus, dialogs, and common controls.
- Localization, including Simplified Chinese and English.
- UI scaling and display adaptation.
- Game-specific UI composition and themes.

The UI layer sends commands to game and simulation APIs. It does not bypass permissions or mutate authoritative world data.

The exact UI toolkit and whether native/browser UI implementations share a rendering backend remain open implementation decisions.

## 8. Resource and asset contracts

**LARI — Lelele Asset Resource Infrastructure** is the planned shared asset-management boundary. It owns stable asset identities, metadata, import provenance, dependency references, runtime variants, validation, caching, and loading contracts.

Developers may author resources in external tools. LWE provides import and validation workflows rather than requiring a specific editor. The default project policy is to preserve editable source assets separately from optimized runtime artifacts, while allowing project-level source-retention choices.

The detailed import, asset-package, incremental-update, and open resource-distribution design is maintained in [Asset and Resource Pipeline](ASSET_PIPELINE.md).

A game package should be able to omit unused dimension-specific asset types and runtimes.

## 9. Performance and fallback

Presentation quality may adapt to device capability, memory, frame budget, and network conditions. Such adaptation may reduce visual/audio detail but must not silently reduce authoritative simulation correctness.

Rendering and animation LOD are separate from simulation fidelity (AMSA). A distant character may use a simpler visual representation while still retaining required social, economic, ownership, and event state.

## 10. Open implementation decisions

- Concrete GBI support matrix, API versions, and backend fallback order.
- 2D and 3D renderer implementation technologies.
- Importer format matrix and shared asset tooling.
- Animation data format and runtime.
- Audio backend and codec policy.
- UI toolkit and accessibility implementation.
- GPU/CPU fallback behavior and performance budgets.
- Browser, desktop, and future native-engine integration.
