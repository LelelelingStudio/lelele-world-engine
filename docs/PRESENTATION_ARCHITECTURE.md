# Presentation Architecture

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

## 4. Animation — LANI

**LANI — Lelele Animation Infrastructure** is the proposed animation boundary. The short name is selected to avoid confusion with **LIAI** (intelligence infrastructure).

Responsibilities:
- 2D sprite and skeletal animation.
- 3D skeletal, transform, and blend animation.
- Animation state machines and transition rules.
- Animation events and synchronization markers.
- Retargeting and reusable animation definitions where supported.
- Animation evaluation budgets and level-of-detail policies.

Animation is presentation by default. If an animation represents a meaningful world action, its authoritative start/result must be driven by simulation state or validated events, not by a visual clip alone.

## 5. Audio — LASI

**LASI — Lelele Audio System Infrastructure** is the proposed shared audio boundary.

Responsibilities:
- Sound-effect and music playback interfaces.
- Spatial audio where supported.
- Audio buses, mixing, volume, and output-device management.
- Streaming, caching, and asset lifetime.
- Event-driven audio cues.
- Accessibility options and runtime capability adaptation.

The audio API should be reusable by both 2D and 3D games. Spatialization quality may differ by runtime and device.

## 6. User interface and input

A shared UI/input contract should provide:
- Input actions and device abstraction.
- Focus, navigation, and accessibility semantics.
- Windows, panels, menus, dialogs, and common controls.
- Localization, including Simplified Chinese and English.
- UI scaling and display adaptation.
- Game-specific UI composition and themes.

The UI layer sends commands to game and simulation APIs. It does not bypass permissions or mutate authoritative world data.

The exact UI toolkit and whether native/browser UI implementations share a rendering backend remain open implementation decisions.

## 7. Resource and asset contracts

Presentation systems should use versioned asset metadata and stable resource identifiers. Game packages should declare:
- Asset IDs and resource types.
- Format and import settings.
- Runtime compatibility.
- Optional quality variants and LOD groups.
- Dependencies and license/attribution metadata.
- Localization and accessibility metadata where relevant.

A game package should be able to omit unused dimension-specific asset types and runtimes.

## 8. Performance and fallback

Presentation quality may adapt to device capability, memory, frame budget, and network conditions. Such adaptation may reduce visual/audio detail but must not silently reduce authoritative simulation correctness.

Rendering and animation LOD are separate from simulation fidelity (AMSA). A distant character may use a simpler visual representation while still retaining required social, economic, ownership, and event state.

## 9. Open implementation decisions

- Rendering backend and graphics API selection.
- 2D and 3D renderer implementation technologies.
- Shared asset pipeline and import tooling.
- Animation data format and runtime.
- Audio backend and codec policy.
- UI toolkit and accessibility implementation.
- GPU/CPU fallback behavior and performance budgets.
- Browser, desktop, and future native-engine integration.
