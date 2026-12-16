# Project Overview

## 1. Purpose

Lelele World Engine (LWE) is a reusable, modular world-simulation core. It is intended to power multiple independent games and simulation projects without tying the core to one genre, one world, or one rendering engine.

The first priority is the simulation core itself—not a particular game and not a new graphics/game engine. The first executable milestone is the local-first 2D Core MVP; its scope and acceptance criteria are defined in [MVP Product Definition](MVP_PRODUCT_DEFINITION.md).

## 2. Long-term product direction

The same core should be reusable by projects with very different themes, for example:

- **Project Earthlife**: a modern fictional society and everyday-life simulation.
- **Family development simulation**: family history, generations, relationships, and changing living conditions.
- **Rural-to-city-to-country development simulation**: communities, settlements, institutions, and large-scale development.
- **Mortal cultivation simulation**: character growth and fictional cultivation systems.

These are future application directions, not a commitment that all games will be developed at once.

## 3. World philosophy

The simulated world should operate according to its own rules rather than treating the player as the center of existence.

- NPCs, families, organizations, companies, institutions, and governments can continue to act according to simulation rules while the player is elsewhere.
- A player is an ordinary participant in the world, not an omnipotent controller.
- Characters may have lifecycles, relationships, work, education, housing, and changing circumstances.
- Events should have causes and consequences rather than being an uncontrolled stream of random occurrences.
- Simulation detail may vary by distance, relevance, and available computing resources.

The world is intended to be fictional. It may model broad social concepts and institutions, but should use original names, settings, maps, characters, assets, and expressive presentation rather than copying a real country, city, company, or another game's distinctive expression.

## 4. Scope and development approach

The long-term architecture may represent a complete planet or large world. Actual development should begin with a manageable single-city/district proving ground after the minimum Core Runtime is runnable. The scenario validates reusable foundations; it must not make city-specific rules mandatory Core behavior.

The initial product direction is single-player first, with LAN multiplayer supported by the architecture. Internet multiplayer and dedicated always-on worlds are later possibilities, not prerequisites for the first implementation.

## 5. Design principles

1. **Reusable core** — shared simulation capabilities should not be embedded in one game's content.
2. **Modularity** — systems can be enabled, disabled, replaced, extended, and versioned.
3. **Independent worlds** — each world has its own identity, clock, state, and saves.
4. **Local-first** — the player's device can run the simulation without a mandatory hosted server.
5. **Optional cloud services** — cloud backup or dedicated hosting may be added, but must not be required for basic local play.
6. **Separation of concerns** — simulation, rendering, UI, transport, and persistence have clear interfaces.
7. **Extensibility** — future themes and a future Lelele game engine should be able to integrate through documented interfaces.
8. **Bilingual foundation** — at minimum, Simplified Chinese and English should be supported by core-facing tools and system UI.

## 6. What LWE is not

- It is not currently a standalone graphics engine.
- It is not a single game or a fixed genre framework.
- It does not require a permanent central server.
- It is not intended to copy Minecraft, The Sims, or another existing game's code, assets, UI, or distinctive expression.

## 7. Current stage

This repository is the design baseline. All undecided implementation choices must remain explicitly marked as open rather than silently treated as settled. New readers should start with [Getting Started](GETTING_STARTED.md); technical abbreviations are collected in the [Glossary](GLOSSARY.md).
