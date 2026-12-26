# Multiplayer and Host Migration

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. Initial multiplayer target

LWE should support LAN multiplayer without requiring a purchased server.

- One player hosts a world.
- The host opens LAN access and may configure a password.
- Other players discover the host or enter connection details and join.
- Each player controls their own character in the same world instance.
- World time and authoritative social/world events are advanced by the shared host instance.
- If the host shuts down, the world normally pauses unless a valid host migration succeeds.

Internet friend-joining and dedicated always-on worlds are later extensions.

## 2. Host-authoritative model

The initial model is hybrid in presentation but host-authoritative in simulation:

- Host: owns authoritative world state, validates actions, advances world time, and commits final results.
- Client: handles local input, presentation, animation, and client-side prediction.
- Optional client computation: may produce candidate results for eligible tasks, but the host validates and confirms them before they affect authoritative state.

Clients must not directly write authoritative world state.

Examples of potentially delegable work include independent NPC-behavior candidates, non-critical environmental calculations, path-search candidates, and statistical estimates. High-impact outcomes such as ownership transfers, transactions, and final world-state changes remain host-validated.

## 3. Permissions for client computation

Client computation is disabled by default.

Three distinct permissions are required:

1. **World-level permission** — the host owner explicitly enables the global “allow clients to help with host computation” setting.
2. **Administrator permission** — the host owner may grant administrators permission to manage eligible clients and task policies. Administrators cannot override the host owner's global switch.
3. **Device-owner consent** — each client device owner must explicitly agree to contribute that device's resources.

All permissions must be revocable. A client should be able to stop contributing, and the host should safely reclaim or reassign its tasks.

## 4. LAN administration

The host owner can define which connected clients are eligible for computation. The scheduler should automatically rank eligible clients using task-specific criteria.

Administrator status may provide a small scheduling preference if configured, but identity must not be confused with computational reliability or correctness.

## 5. Host migration

Two migration modes are desired.

### Graceful migration

When the current host intentionally exits:

- Evaluate pre-authorized candidate hosts.
- Check candidate consent, LAN availability, software permissions, device capability, and version compatibility.
- Save a consistent handoff checkpoint.
- Transfer host authority and resume only after the new host confirms ownership.

### Unexpected interruption

For a crash, power loss, or network interruption, automatic migration is allowed only when all required conditions were pre-authorized and can be verified.

Required safeguards include:

- Authorization from the original host owner.
- Acceptance by the candidate device owner.
- Candidate host readiness and permission to host.
- A consistent recoverable world state.
- A unique **World Host Lock** or equivalent fencing mechanism.
- Migration logs and revocable authorization.

The design must prevent the old host and new host from simultaneously advancing the same world. If exclusive ownership cannot be proven, the safe behavior is to pause rather than create two competing authoritative worlds.

## 6. Recovery after disconnect

Task recovery is differentiated by task importance:

- Important/authoritative tasks: reclaim immediately.
- Ordinary tasks: wait briefly if appropriate, then reassign.
- Checkpointable tasks: resume from the latest verified checkpoint.
- Already confirmed results: retain and do not apply twice.

Tasks need stable IDs, execution/version identifiers, and result-confirmation state to prevent duplicate commits. A returning client must be re-evaluated before receiving new work.

When the host owner disables client computation, all delegated work must be safely stopped or reclaimed.

## 7. Network security and trust

The eventual protocol must authenticate peers, protect session credentials, validate all client messages, defend against replay/duplicate submissions, and treat client-computed results as untrusted until verified. LAN availability must not imply administrative trust.

Protocol, encryption choices, NAT traversal, internet relay, and identity model remain open.
