# Procedural World Generation and Seed System

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. LWGS — Lelele World Generation System

LWGS is the proposed system for generating coherent worlds rather than isolated random objects.

The world may be generated in dependent stages:
1. Natural geography: landforms, oceans, rivers, climate, and resources.
2. Ecology: vegetation, animals, and ecological relationships.
3. Languages and cultures: linguistic rules, cultural variation, and naming conventions.
4. Settlements and population: settlement locations, population distribution, and transport links.
5. Political organization: countries, regions, administrative structures, and governance.
6. Society and economy: institutions, companies, markets, occupations, and social groups.
7. Individuals and families: people, family relations, biographies, and social connections.
8. Historical development: settlement formation, migration, institutional changes, technological development, and other causal events.

Generation stages must exchange constraints and results. For example, settlement placement should consider terrain, water, climate, resources, and transport rather than selecting arbitrary map coordinates.

The generator should validate outputs and repair or regenerate local regions when constraints fail. Game-specific exceptions (such as underwater cities or magical settlements) must be explicit rules rather than accidental invalid states.

## 2. WSS — World Seed System

WSS is the proposed seed-management foundation.

Each world has a master seed. Independent subsystems derive separate random streams, for example:
- Geography.
- Climate.
- Ecology.
- Culture.
- Names.
- Population.
- History.
- Economy initialization.

A change in one subsystem should not shift every other subsystem's random sequence. Derivation should use stable identifiers and versioned derivation rules; local generation tasks may derive streams from stable region/entity/task identifiers.

## 3. Reproducibility contract

The same master seed alone is not sufficient to guarantee the same world forever.

Reproduction requires matching:
- Master seed and seed-derivation version.
- World-generation algorithm version.
- Core and relevant module versions.
- Configuration and content definitions.
- Any external generation inputs that affect output.

The save must record these values. After a world begins evolving, its current save state—not the seed alone—is authoritative.

A generator update must not silently regenerate or rewrite an existing world.

## 4. Partial regeneration

The design should allow a specific region or generation domain to be regenerated without changing unrelated areas, where dependencies permit it.

Partial regeneration must check references and dependencies. For example, regenerating a city cannot silently invalidate existing residents, property, roads, history, or political boundaries. The tool should provide a preview and report affected entities.

## 5. LNG — Lelele Name Generation System

LNG is the proposed naturalistic name-generation subsystem. Its purpose is to create new names from linguistic rules rather than select complete names from a fixed list.

It may use:
- Phoneme inventories and allowed sound sequences.
- Syllable and morpheme formation rules.
- Orthographic conventions.
- Stress and pronunciation constraints.
- Language-family and regional variation.
- Name-category rules (personal names, surnames, places, organizations, pets).
- Historical sound changes and local naming conventions.

The system should generate candidate names, evaluate pronounceability and spelling, detect collisions within relevant scopes, and retry or adjust when needed.

Name generation should be category-aware. A country name, a city name, a person's name, and a company name should not all use the same unconstrained concatenation algorithm.

## 6. Contextual naming

Names may reflect generated world context:
- Place names can relate to geography, settlement history, or local language.
- Personal names and surnames can reflect cultural and historical conventions.
- Organizations can reflect purpose, founders, location, and naming traditions.
- Pet names can reflect owner preferences, language, and in-world culture.

The system may expose optional developer-provided language rules and naming styles. These are rule sets, not fixed complete-name lists.

## 7. Quality and originality checks

Generated names should be readable and pronounceable in their intended language. They should avoid awkward sound sequences, accidental collisions, and unintended resemblance to protected real-world brands or distinctive fictional names where practical.

The generator cannot guarantee that every random string is globally unused. Games may provide reserved terms, prohibited terms, or collision dictionaries as validation constraints; these checks do not replace procedural generation.

## 8. Historical consistency

Generated history must be grounded in actual generated or simulated events. Narrative descriptions may summarize history, but generated prose must not fabricate authoritative events that never occurred in the world state.
