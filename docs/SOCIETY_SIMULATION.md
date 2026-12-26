# Society, Economy, Politics, and Organization Simulation

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. LSSI — Lelele Society Simulation Infrastructure

LSSI is the proposed umbrella for reusable social simulation. It should support modern, historical, science-fiction, fantasy, and other fictional settings without hardcoding one real-world political or economic model.

The umbrella coordinates domain systems with explicit interfaces. It does not require every game to enable every subsystem.

## 2. LESI — Economic Simulation

Proposed economic domains:
- Resources and inventories.
- Production and supply chains.
- Consumption by people, households, and organizations.
- Markets, supply, demand, and price formation.
- Trade and transactions.
- Money, assets, liabilities, and finance.
- Labor, occupations, employment, and wages.
- Enterprise operations.
- Economic statistics and aggregation.

Prices should arise from configured economic rules and relevant conditions rather than being independently randomized each time. A game's rules may define money-based, barter, rationing, mixed, or fictional economic systems.

Financial quantities need a precision-safe representation; ordinary floating-point arithmetic should not be assumed safe for authoritative money accounting.

Transactions that change ownership or balances require atomic validation and commit through the event/transaction infrastructure.

## 3. LPSI — Political Simulation

Political entities may include countries, regions, municipal governments, public institutions, and game-specific political organizations.

A political entity may track:
- Stable identity and type.
- Territory and jurisdiction.
- Governance structure and leadership.
- Applicable laws and institutions.
- Budget and public resources.
- Authority and delegated powers.
- Population and administrative relationships.
- Historical changes.

Government forms, leadership selection, administrative hierarchy, and policy rules should be configurable game systems, not hardcoded assumptions.

Political jurisdiction is not identical to spatial containment. The design must allow enclaves, special administrative areas, shared jurisdiction, and non-contiguous territories.

## 4. LOI — Organization Infrastructure

A shared Organization model may support companies, schools, hospitals, research institutions, families, clubs, public agencies, guilds, sects, farms, and other groups.

Common organization data may include:
- Organization ID, type, name, creation time, and lifecycle state.
- Members, roles, departments, leadership, and permissions.
- Assets, funds, facilities, and inventory.
- Goals, operating rules, and activity state.
- Relationships with other organizations.
- Historical records.

Organizations should be able to operate according to their domain rules. An enterprise may plan production and hiring; a school may manage enrollment and education; a family may manage household resources and relationships.

Organizational decisions may use LIAI agents, but must be validated by the relevant domain systems.

## 5. LCSI — Social Structure and Relationships

LCSI models social groups and relationships beyond pairwise personal relationships.

Potential structures include households, families, communities, workplaces, schools, occupational groups, cultural groups, interest groups, and other game-defined populations.

Memberships and relationships may overlap. A person can simultaneously belong to a household, family, workplace, school, community, and voluntary association.

Group membership should have explicit rules, history, and status. It should not be inferred solely from physical proximity.

## 6. LISI — Institutions and Rules

LISI provides configurable institutions and rule frameworks, such as property, employment, education, taxation, trade, inheritance, and administrative systems.

An institution/rule definition should include:
- Stable ID and version.
- Establishing authority.
- Scope and applicable entities.
- Effective and expiry times.
- Conditions and procedures.
- Enforcement authority and consequences.
- Historical changes.

Rules are data-driven where practical, versioned, traceable, and subject to permissions. Different games can replace or extend institutional systems.

## 7. LHSI — History and Social Change

LHSI organizes historical records based on actual world events.

A historical record may reference:
- Event ID and causal links.
- Related entities and organizations.
- World time and location.
- Trigger/cause and committed outcome.
- Related records and sources.
- Confidence/provenance where information is incomplete.

Narrative summaries are a presentation of the underlying history, not an authority that can invent or rewrite world state.

## 8. LRE — Lelele Rules Engine

LRE is the proposed common rules execution service for configurable world/game rules.

Examples include age thresholds, production recipes, organization requirements, settlement growth conditions, profession requirements, resource costs, and behavior constraints.

Rules should be:
- Versioned and attributable.
- Data-driven where practical.
- Composable with declared dependencies.
- Validated before activation.
- Traceable during execution.
- Permission-aware.
- Protected against unbounded execution and conflicting definitions.

Modules may register rules through documented APIs. They must not bypass permissions or directly overwrite other modules' private state.

## 9. Integration and scale

LSSI integrates with life simulation, agent decision-making, entities, events, time domains, spatial systems, world generation, persistence, and multiplayer.

AMSA multi-scale simulation may aggregate distant population, markets, organizations, and regional trends. Aggregation must preserve important invariants and support reconciliation when an area returns to detailed simulation.

The first implementation should be deliberately small: a limited settlement with a small number of households, organizations, goods, and institutions. Large population scale is a later performance target, not an initial assumption.
