# Asset and Resource Pipeline

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

This document records the planned asset-management direction for LWE presentation and game packages. It is a design specification, not an implemented importer or marketplace.

## 1. LARI identity and scope

**LARI — Lelele Asset Resource Infrastructure** is the planned shared asset/resource infrastructure.

LARI manages asset identity, metadata, import processing, derived runtime variants, dependencies, validation, caching, and runtime loading. It is not the authoritative world-simulation database and does not require a particular authoring application.

## 2. Authoring-tool independence

Developers may create assets with external tools such as Blender, Aseprite, Krita, audio editors, CAD/modeling tools, or their own pipelines.

LWE should provide documented import interfaces and validation rules rather than forcing creators to use a proprietary LWE editor. The exact supported formats will be selected by asset type and implementation stage.

Potential source formats include PNG/JPEG/SVG for images, glTF for interoperable 3D assets, and common audio formats. FBX or other formats may be supported through optional importers where licensing and maintenance permit. This list is a candidate matrix, not a promise that every format ships in the first release.

## 3. Source assets and runtime artifacts

The default project policy is to preserve source assets and generate optimized runtime artifacts separately.

- Source assets remain editable and can be re-imported.
- Runtime artifacts may be converted, compressed, packed, or platform-specialized.
- Developers may configure source retention for their own project and build pipeline.
- If source retention is disabled, the tooling must clearly warn that future re-editing/re-import may require the original external file or backup.
- Runtime builds should not need to ship editable source files unless the product chooses to include them.

A source file and its derived artifacts are linked by stable asset identity and import provenance.

## 4. Stable identity and metadata

Every asset receives a stable, namespaced asset ID. File paths and display names may change without changing identity.

Metadata should include, as applicable:
- Stable asset ID and asset type.
- Source location and source fingerprint.
- Importer name/version and import settings.
- Derived artifact variants and platform/runtime compatibility.
- Dependencies and references.
- Optional quality levels and LOD groups.
- Localization and accessibility metadata.
- License, attribution, author, and redistribution conditions.
- Content hashes for integrity and cache validation.

A URI-like identifier may be used for display or references, but the final canonical ID syntax remains an implementation decision.

## 5. Import and processing pipeline

The planned pipeline is:

1. Discover and identify source files.
2. Validate file type, size, structure, and basic integrity.
3. Run the appropriate importer.
4. Generate optimized runtime artifacts and optional quality variants.
5. Resolve references and dependencies.
6. Record metadata, provenance, licenses, and content hashes.
7. Run compatibility checks.
8. Publish artifacts to the local project asset index.

Import must be reproducible where practical: importer version and settings are recorded so assets can be rebuilt consistently. Failed imports should not overwrite the last known-good artifacts.

## 6. Runtime loading and caching

Runtime resource management should support:
- On-demand loading and asynchronous preparation where supported.
- Reference/lifetime tracking and safe release.
- Memory and disk caches with integrity checks.
- Predictive prefetching based on likely presentation needs.
- Progressive loading and quality fallback.
- Platform capability selection.
- Clear diagnostics for missing, incompatible, or corrupt assets.

Asset streaming is separate from world simulation. Unloading a visual asset must not delete or simplify authoritative world entities or simulation records.

## 7. Quality variants

An asset may provide multiple quality variants, such as high-, medium-, and low-detail models or textures. The runtime may select a variant based on device capability, memory, frame budget, display scale, and user settings.

Quality selection is a presentation decision. It must not alter simulation state, entity identity, or save semantics.

## 8. Incremental updates

Asset packages should support versioned manifests and content-hash-based updates. When a new version is available, the updater should fetch only changed artifacts where the distribution source supports it.

Updates must be staged and verified before activation. A failed or interrupted update must retain the previous usable asset set. Games must remain able to use already installed assets offline.

## 9. Open resource distribution

LWE Hub may provide an asset/resource directory with three compatible distribution paths:

- **Official directory:** resources published or curated by the LWE project.
- **Open community publishing:** third-party creators may publish resources under their own identities and licenses, subject to transparent platform rules.
- **External sources:** projects may register or use independent resource catalogs, mirrors, and direct links.

The official directory is a service, not a runtime dependency. Installed assets must remain usable if the official service is unavailable.

Publishing rights are not exclusive to the official team. Creators choose the license for their own work and retain applicable rights. The platform may enforce clear rules against malware, impersonation, fraudulent metadata, and substantiated rights violations. Moderation decisions should provide reasons and an appeal path. Security and file-integrity checks are distinct from subjective quality curation.

The exact hosting architecture, moderation workflow, payment policy, and API are undecided. No requirement for a paid central server is assumed.

## 10. Compatibility with modules and games

Asset packages should declare compatible LWE core/presentation versions, asset schema versions, required import/runtime capabilities, dependencies, and license metadata. LPM may manage installable asset packages where appropriate; LARI owns asset-specific metadata and runtime loading contracts.

A game may use local assets, official assets, community assets, or external catalogs. No game should require LWE Hub connectivity to load assets already installed locally.
