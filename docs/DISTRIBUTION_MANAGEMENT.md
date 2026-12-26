# Distribution Management

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. Identity

**LWEDM — LeleleWorldEngine Distribution Management** is the proposed distribution-management system for products built on or derived from Lelele World Engine.

The name intentionally begins with **LeleleWorldEngine**, not the studio-wide **Lelele** prefix, because the studio maintains multiple independent projects.

LWEDM is a product/distribution management layer, not a world-simulation subsystem and not a mechanism for overriding open-source license rights.

## 2. Distributor autonomy

A downstream game or product team may configure its own official distribution. Subject to the licenses of included components and applicable law, the product team may decide:

- Product name, branding, interface, and game-specific features.
- Which optional LWE components are bundled in its own release.
- Whether its release includes Mods-API or Mods-Dev.
- Whether its own product displays an official Mod Center.
- Whether it operates an official catalog or recommends selected mods.
- Whether it provides official mod hosting, downloads, or support.
- Which update channels and release packages it publishes.
- Its own review, moderation, compatibility, and support policies for official services.

A distributor may choose not to provide an official mod service. This does not imply that users are technically or legally prevented from modifying their own copies where the applicable open-source licenses permit it.

## 3. Roles and permissions

A product owner may delegate scoped roles:

| Role | Intended permissions |
|---|---|
| Owner | Full product ownership, role assignment, release policy, and service configuration |
| Distributor | Manage release channels, packages, distribution metadata, and official catalog settings |
| Maintainer | Maintain product builds, compatibility metadata, and approved updates |
| Reviewer | Review submissions for the product's official mod catalog |
| Support Operator | Handle support and moderation tasks within explicitly granted scope |

Permissions should be granular and scoped to a product, release channel, catalog, or task. A role must not silently grant access to unrelated products or user data. Sensitive actions should be logged, and access should be revocable.

The role names describe a proposed permission model; exact permission bits and account architecture remain open.

## 4. Mod support configuration

A release profile may define settings such as:

- mod_support.enabled
- mod_support.bundle_api
- mod_support.bundle_devtools
- mod_support.show_mod_center
- mod_support.official_catalog
- mod_support.allow_external_mods
- mod_support.official_downloads

These settings describe the behavior and services of that distributor's own build. They are not universal restrictions on all downstream forks or independently rebuilt versions.

If Mods-API is absent, a product may still display its Mod Center and explain that the API is required. If the product chooses to offer an in-app installer, it must verify compatibility, source authenticity, package integrity, permissions, and license metadata before installation. If no official installation service is offered, the UI should state that clearly rather than implying that installation is available.

## 5. Open-source license boundary

Distribution configuration must not be used to contradict the license of included source code or binaries.

In particular:
- A distributor may omit optional components from its own package where the component architecture and licenses permit.
- A distributor may choose not to operate an official catalog, hosting service, or installer.
- A distributor must preserve required notices and comply with the applicable licenses for code it redistributes.
- Where a component is under GPL-family terms, recipients retain the rights granted by that license, subject to its conditions. Product configuration cannot revoke those rights.
- Third-party components retain their original licenses.
- The final LWE license and component-by-component licensing policy remain undecided.

This document is not legal advice. License compatibility must be reviewed before each release.

## 6. Relationship to LPM and Mods-API

- LPM (Lelele Package Manager) resolves and installs packages, dependencies, versions, integrity metadata, and license metadata.
- Mods-API provides the runtime loading, registration, permissions, compatibility, and sandbox interfaces for mods.
- Mods-Dev provides mod authoring and testing workflows.
- LWEDM defines how a particular downstream product packages, exposes, and supports these capabilities in its own distribution.

These are separate responsibilities and should communicate through documented package and distribution manifests.
