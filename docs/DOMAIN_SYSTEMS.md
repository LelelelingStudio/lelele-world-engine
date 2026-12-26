# Domain Systems

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

This document records the current design boundaries for reusable Level 2 domain systems. These are architecture decisions or proposals, not implemented software.

## 1. Domain-system principles

- Domain systems are optional unless a specific game declares them required.
- A domain system owns its domain rules and workflows; it does not duplicate foundational services.
- Shared infrastructure remains authoritative: LEI for events, LRE for rule execution, LOI for organizations, LLSI for life state, LSI for space, and LESI for economic transactions.
- Dependencies must be declared in package metadata and resolved by LPM. The list below is not a requirement to install every system together.
- Systems communicate through documented APIs, events, queries, and transactions rather than accessing one another's private data.

## 2. Health — LHeSI

**LHeSI — Lelele Health Infrastructure** manages health-state models and healthcare services.

Responsibilities:
- Health status and health-related changes for supported life entities.
- Disease and recovery models at the abstraction level selected by each game.
- Nutrition-related health, immunity, rehabilitation, and mental-wellbeing models where appropriate.
- Healthcare workflows: appointments, examinations, treatment plans, admissions, care, and recovery.
- Healthcare capacity and resources, including staff, facilities, equipment, beds, and supplies.
- Public-health monitoring and coordination with environmental and social systems.

Boundaries:
- LLSI owns general life-cycle and biological foundations; LHeSI owns health-domain interpretation and healthcare workflows.
- LOI represents hospitals and other healthcare organizations; LHeSI defines their healthcare operations.
- LESI handles economic transactions and resource costs.
- Game simulations are fictional models, not real-world diagnosis or medical advice.

## 3. Education — LEdSI

**LEdSI — Lelele Education Infrastructure** manages education institutions, learning processes, and knowledge transmission.

Responsibilities:
- Schools, universities, training centers, and other education providers.
- Courses, curricula, learning materials, schedules, and teaching roles.
- Learning progress, assessment, qualifications, and education history.
- Access to education, institutional capacity, and resource planning.
- Knowledge transmission between individuals, organizations, and generations.

Learning outcomes should be based on learning experiences, access, teaching quality, practice, and demonstrated mastery. The system should not grant arbitrary skill increases without a modeled basis. LOI owns education organizations as entities; LEdSI owns education-specific workflows.

## 4. Justice — LJSi

**LJSi — Lelele Justice Infrastructure** manages legal institutions and justice workflows.

Responsibilities:
- Case registration, review, investigation workflows, hearings, decisions, appeals, and closure.
- Courts, arbitration, mediation, and other justice institutions.
- Case records, participants, evidence references, applicable rules, decisions, and procedural history.
- Rights, obligations, contracts, property disputes, and legal remedies as modeled by a game.

Legal rules are versioned and executed or validated through **LRE — Lelele Rules Engine**. LJSi manages justice procedures and case state; it does not replace LRE or the underlying event/history systems. Case evidence should reference LEI events and authoritative world records where possible.

A game may define modern, historical, fictional, magical, or cultivation-world legal institutions. The core provides workflow and data contracts, not one mandatory legal code.

## 5. Public Safety — LPSecI

**LPSecI — Lelele Public Safety Infrastructure** manages public safety, risk monitoring, and emergency coordination.

Responsibilities:
- Community and public-space safety state.
- Risk monitoring, alerts, and incident coordination.
- Emergency services and response organization workflows.
- Preparedness, resource coordination, continuity, and recovery.
- Safety of public facilities and essential services.

Fire, emergency management, community safety, and related capabilities are feature modules or subdomains under LPSecI. LOI represents the organizations; LPSecI manages their public-safety responsibilities. LNWI models natural hazards and environmental conditions; LPSecI coordinates social response and recovery.

The system is intended for world simulation, resilience planning, and education. It does not provide real-world attack or harm-enabling procedures.

## 6. Goals and Tasks — LGOI

**LGOI — Lelele Goals & Objectives Infrastructure** manages goals, objectives, plans, and tasks for entities and organizations.

Goals may belong to:
- Individuals and NPC agents.
- Families and households.
- Businesses and other organizations.
- Schools, cities, regions, and countries.
- Larger societies or civilizations.
- The player, when a game uses explicit player objectives.

A goal describes a desired state. An objective may break a goal into milestones. A plan describes a possible route. Tasks are actionable work items with prerequisites, owners, resources, deadlines, and completion criteria.

Example:
- Goal: an individual wants to enter a healthcare profession.
- Objectives: obtain relevant education and qualifications.
- Tasks: research programs, apply, attend courses, and complete assessments.

The same pattern applies to an enterprise expanding production or a city improving public transport. NPCs and organizations can form and revise goals from their own information, needs, resources, constraints, and beliefs; player involvement is not required.

LGOI does not execute world changes itself:
- LIAI/LNAI may help evaluate options and propose plans.
- Domain systems validate whether actions are legal and feasible.
- LEI schedules and commits authoritative world events.
- LAMS may provide agent-specific remembered context.
- LGOI tracks goal/task state and evaluates progress.

Lifecycle states are configurable. A baseline may include Created, Evaluated, Accepted, Active, Progressing, Completed, Failed, Cancelled, Paused, Expired, and Replaced. State transitions must be validated and recorded.

## 7. Natural world — LNWI

**LNWI — Lelele Natural World Infrastructure** remains the domain system for natural environments. Hydrology, environment, weather/climate, and natural hazards are subsystems beneath LNWI, not separate Level 2 systems.

LNWI provides natural-world state and hazard models. LPSecI handles public response and coordination. LSI owns spatial representation; LSK provides scientific models where selected; LEI records consequential changes.

## 8. Built environment, transport, energy, manufacturing, and agriculture

The current planned domain systems remain:
- **LBEI** — built environment, buildings, infrastructure, and urban development.
- **LTSI** — transportation and logistics infrastructure.
- **LEnSI** — energy production, conversion, storage, distribution, and consumption.
- **LMfSI** — manufacturing and industrial production.
- **LAgSI** — agriculture and food production.

Their detailed boundaries and dependencies should be expanded into dedicated specifications before implementation.

## 9. Dependency policy

No domain system should be treated as universally mandatory merely because it is listed here. For example:
- A small exploration game may need LSI but not LHeSI or LEdSI.
- A city simulation may select LSSI, LBEI, LTSI, LEnSI, LHeSI, and LEdSI.
- A cultivation game may use LGOI with custom progression and justice modules.
- A scientific sandbox may select LSK and LExI without installing the full society stack.

LPM must validate declared dependencies, version compatibility, conflicts, and licenses for the actual selected configuration.
