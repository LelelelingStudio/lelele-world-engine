# Intelligence and AI Infrastructure

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. LIAI — Lelele Intelligence Infrastructure

LIAI is the proposed shared intelligence foundation for all LWE-based games. It provides common interfaces for perception inputs, goals, decision requests, action proposals, memory, learning, and decision diagnostics.

Different game genres may supply different behaviors and domain rules while reusing the same infrastructure.

Potential agent types include:
- Individual characters and NPCs.
- Animals and other simulated agents.
- Companies and organizations.
- Government or institutional agents.
- Game-specific and mod-provided agents.

A shared intelligence interface does not mean every agent uses the same decision algorithm or model.

## 2. LNAI — Lelele Native Agent Intelligence

LNAI is the lightweight agent runtime.

The intended model is one shared runtime processing many agents, not one operating-system process or model copy per NPC. Each agent retains its own state, memory references, personality parameters, goals, and decision history.

LNAI should support different fidelity tiers:
- Low-frequency/aggregate decisions for distant or low-priority agents.
- Standard decisions for ordinary active agents.
- Higher-detail decisions for nearby, important, or currently interacting agents.

The scheduler should batch compatible work and respect CPU, memory, thermal, and host-policy limits.

## 3. LWM-20 — lightweight model target

**LWM-20** is a proposed optional compact model, with an approximate target file size of 20 MB. This is a design target, not an existing model or measured benchmark.

Potential tasks:
- Simple classification and situation recognition.
- Ranking or selecting among bounded action candidates.
- Lightweight intent or context interpretation.
- Structured decision assistance.
- Small-scale text understanding where a game needs it.

It is not intended to replace deterministic simulation systems, precise calculations, the rules engine, or a large language model.

A model with this size may have limited general language capability. Actual quality, latency, memory footprint, and supported tasks must be tested on target devices. Quantization may reduce parameter storage, but actual package size includes model architecture, tokenizer/vocabulary, metadata, runtime, and other assets.

### Shared model weights
If used by many NPCs, the model weights should normally be loaded once per runtime and shared. Individual agents store their own state and memory; they do not each receive a separate copy of the model.

### Optional loading
The engine must work without LWM-20. Proposed modes:
- **Rule Mode** — deterministic rules/algorithms only.
- **Hybrid Mode** — rules plus optional LWM-20 assistance.
- **Extended AI Mode** — rules, compact model, and optional larger local or external model integration.

The exact default mode is a game/runtime configuration decision.

## 4. Decision safety and authority

AI outputs are proposals, not authoritative world mutations.

A proposed action must pass through:
1. Input/state validation.
2. Permission and capability checks.
3. Relevant domain-system validation.
4. Event/transaction processing.
5. Authoritative commit.

For example, an agent may propose a purchase, but the economy system validates funds, stock, price, ownership, and transaction constraints before committing.

External or mod-provided models must follow the same boundary. They cannot bypass the world permission model or write authoritative state directly.

## 5. Reproducibility and decision records

World generation and important simulation decisions should be reproducible where practical.

- Use isolated random streams for independent tasks.
- Record model/runtime versions and relevant configuration.
- Use stable decision inputs and explicit sampling seeds where supported.
- Record committed outcomes for important decisions.
- Do not assume that model inference is bit-identical across different hardware or inference runtimes.
- Multiplayer host authority validates and commits authoritative results.

A save/recovery system must not depend solely on rerunning a model to reconstruct a past outcome.

## 6. LAMS — Lelele Adaptive Memory System (proposed)

LAMS is a proposed next-stage design for shared agent memory and adaptation. It has not yet been fully specified.

Expected topics include:
- Short-term and long-term memory.
- Episodic, semantic, and procedural memory categories.
- Memory relevance, decay, and consolidation.
- Privacy/permission boundaries between agents.
- Learning from experience without corrupting authoritative history.
- Memory versioning, persistence, and save migration.
- Bounded memory growth and summarization.

The design should distinguish an agent's remembered belief from objectively true world state. NPCs may have incomplete or outdated information; the simulation must not confuse their memories with authoritative facts.
