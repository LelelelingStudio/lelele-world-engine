# Project Overview

> **Status:** LWE is an early experimental implementation. This overview describes the intended problem and near-term scope, not a claim that long-term capabilities already exist.

## 1. Purpose

Lelele World Engine (LWE) explores a reusable foundation for local world simulation. The initial implementation focuses on a small set of general capabilities: world lifecycle, entity identity, logical time, events, and persistence.

LWE is not currently a general-purpose graphics engine, ready-to-use game framework, or production simulation platform.

## 2. Why build it?

A reusable simulation core may help multiple games share foundations such as independent world state, entities, time progression, causal events, and reliable save/load. Whether LWE provides enough value beyond existing libraries and engines must be demonstrated through working examples and comparisons.

Reuse mature libraries when they solve a problem well. Reimplementing something merely to give it an LWE name is not a sufficient reason.

## 3. Possible proving-ground applications

If the foundation becomes reliable, it may be tested through a small household, settlement, fictional ecology, or fictional cultivation simulation. These are possible test applications, not commitments to build all of them. Choose the first scenario for its ability to expose weaknesses, not for its size or spectacle.

## 4. Working principles

1. Evidence before claims.
2. Small vertical slices before broad subsystems.
3. Reuse before reinvention.
4. Correctness before optimization.
5. Bounded complexity and explicit ownership.
6. Local-first operation without a mandatory hosted service.
7. Honest compatibility and performance claims.
8. Developer usability over architecture jargon.

## 5. Outside the first milestone

A renderer, 3D runtime, planet-scale world, large NPC population, advanced society simulation, AI model, distributed execution, multiplayer, dynamic plugin loader, marketplace, editor, and cloud service are not required to validate the first Core Runtime slice.

## 6. Current implementation

The repository contains a Rust workspace with `lwe-core`, `lwe-storage`, and `lwe-cli`. See [Stage A Runtime Status](STAGE_A_RUNTIME_STATUS.md) for exact implementation behavior and known limitations. The roadmap is conditional on evidence and may change.
