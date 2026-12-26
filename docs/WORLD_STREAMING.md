# World Streaming and Chunk System

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. Purpose

The world should be divided into manageable spatial regions so that simulation, data transfer, memory use, and rendering can scale with player location and device capability.

The current design direction is a uniform square base-chunk grid with adaptive subdivision inside each chunk.

## 2. Base chunks and adaptive detail

- Base chunks use a consistent square footprint.
- A chunk may be internally subdivided to represent more detail where needed.
- Adjacent chunks may use different levels of detail (LOD).
- LOD transitions must avoid visible cracks, gaps, abrupt terrain shifts, and unstable geometry.
- The player’s ground position and height must remain continuous while detail changes.

The exact world coordinate system, chunk dimensions, and subdivision scheme are not yet selected.

## 3. Progressive World Detail Streaming (PWDS)

The proposed system name is **Progressive World Detail Streaming (PWDS)**.

World detail should arrive in successive geometric/content stages rather than merely applying blur to one image:

1. **Coarse stage** — low-data terrain silhouette and broad shapes.
2. **Intermediate stage** — terrain forms and building/vegetation outlines.
3. **Detailed stage** — full models, textures, animation, lighting, and other high-detail content as available.

The transition should preserve spatial consistency. New detail should refine the same underlying world representation rather than visibly replacing it with a differently shaped world.

## 4. Loading range and user controls

- Players can configure how many chunks are loaded around them.
- A host/server owner can set a maximum allowed range in multiplayer.
- The runtime may reduce effective range or detail to respect device and network limits.
- Players may configure detail by distance, but detail must be non-increasing with distance: a farther band cannot have a higher detail level than a nearer band.
- This monotonic rule applies to terrain, buildings, vegetation, and environmental detail.

The UI should explain when the effective range/detail is lower than the requested setting because of resource constraints.

## 5. Dynamic loading priority

Chunk and asset priorities should account for:

- Current camera/view relevance.
- Player position and movement direction.
- Distance.
- Interaction needs.
- Network quality.
- Device performance and memory pressure.
- Prediction confidence.

If the player turns unexpectedly, pending low-priority transfers for the old direction should be paused or deprioritized, completed downloads should be retained when useful, and the new direction should be prioritized immediately.

When movement is aimless or frequently changes direction, the system should reduce aggressive prefetching rather than repeatedly downloading speculative content.

## 6. Adaptive unloading and local cache

Leaving the active loading range should trigger intelligent unloading based on distance, memory pressure, recent access, reload cost, and network state.

- Unloading from memory is not deletion of world data.
- Local disk/browser cache should be retained where useful and within storage limits.
- Cache entries need identity, version, integrity validation, and eviction rules.
- The authoritative world save remains separate from disposable client cache.

## 7. Incremental updates

When a chunk changes, clients should receive only the relevant additions, modifications, and deletions rather than a full replacement whenever possible.

Updates should include version/revision information, be validated before application, and be applied in a way that minimizes visible interruption. Clients must be able to detect stale, missing, or incompatible updates and request a safe refresh.

## 8. Network and performance degradation

When the network is slow or a player enters an unknown region:

- Prioritize nearby geometry and the current view.
- Temporarily reduce distant detail where necessary.
- Keep the player's immediate surroundings coherent.
- Restore detail progressively as bandwidth and compute capacity permit.

## 9. Storage and save boundaries

Browser mode may use IndexedDB for world/configuration/save data, Cache Storage for downloadable assets, and Service Worker support for offline resource delivery. WebAssembly is a candidate for running compiled simulation logic in browsers.

Static hosting can distribute files but cannot keep a simulation running in the background after a browser session closes. Offline elapsed-time handling must use controlled catch-up rules rather than blindly replaying every missed event.

Browser storage can be cleared or quota-limited. Save export/import and user-controlled backups are therefore required. Optional cloud backup may be added later, but is not required for local play.

## 10. Open implementation choices

Chunk size, binary formats, compression, transport protocol, cache quotas, LOD algorithms, and precise storage schemas remain undecided.
