# Project Principles and Scope

> This document is the current source of truth for project posture and prioritization. It overrides older aspirational wording where there is a conflict.

## 1. Mission

Lelele World Engine (LWE) is an experiment in building a small, reusable, local-first foundation for world simulation. Its value is not established by architecture size, subsystem names, or generated code. Its value must be demonstrated by useful working software.

## 2. Working principles

1. **Be modest.** Assume existing projects may already solve the problem better. Research before designing.
2. **Reuse first.** Prefer mature, maintained libraries and formats unless a measured requirement justifies replacing them.
3. **Evidence over ambition.** A proposal is not an implementation; a build is not a passing test; a passing test is not a performance benchmark; a benchmark is not a universal guarantee.
4. **Small vertical slices.** Finish one end-to-end workflow before adding adjacent systems.
5. **Correctness first.** Protect authoritative state, save integrity, and clear failure behavior.
6. **Measure before optimizing.** Define representative workloads, then measure CPU, memory, storage, and latency.
7. **Keep boundaries simple.** Use logical modules inside a small workspace. Split crates, processes, or services only when a real ownership, reuse, security, or platform boundary requires it.
8. **Local-first.** Basic development and simulation must not require a permanent cloud service.
9. **No unnecessary AI dependency.** AI tools may help development, but routine builds and core simulation must remain reproducible without a hosted model.
10. **Change direction when evidence says so.** Remove or simplify abstractions that do not earn their maintenance cost.

## 3. Evidence labels

- **Implemented:** code exists in the default branch.
- **Tested:** automated or documented tests exercise the behavior.
- **CI-verified:** relevant CI checks completed successfully on the stated commit and target.
- **Measured:** a reproducible benchmark or resource measurement is recorded with workload and environment.
- **Proposed:** a design idea, not implemented.
- **Deferred:** intentionally not part of the current milestone.
- **Open:** requires a decision or prototype.

Never describe a feature as complete based only on a name, diagram, plan, generated code, or successful compilation.

## 4. Scope discipline

### Current focus

Complete the Stage A vertical slice described in [Stage A Implementation Plan](STAGE_A_IMPLEMENTATION_PLAN.md).

### After Stage A

Build one small simulation example. Use it to test whether the Core API is actually reusable and pleasant to work with. Only generalize features needed by more than one concrete use case or clearly foundational.

### Research, not commitment

3D, planet-scale worlds, advanced society simulation, agent AI, compact model training, distributed simulation, multiplayer, dynamic plugins, package marketplaces, rendering backends, editors, and distribution services are research topics. They are not active milestones until a concrete use case, cost estimate, dependency/security review, and acceptance test justify them.

## 5. Decision test before adding a feature

Before implementation, answer:
1. What user or developer problem does this solve?
2. Can an existing library or standard solve it adequately?
3. What is the smallest working version?
4. What new dependencies and maintenance costs does it introduce?
5. How will correctness be tested?
6. How will performance/resource use be measured if relevant?
7. What existing work can be removed or avoided?

If these questions cannot be answered, keep the idea in research notes.

## 6. Definition of useful progress

Useful progress means a clean checkout, a working example, tests that detect regressions, understandable errors, recoverable data, and measurements that inform decisions. Documentation should help someone use or verify the code; it should not create the appearance of progress by expanding the architecture.
