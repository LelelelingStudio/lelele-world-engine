# Distributed Computation and Client Caching

> Project posture and prioritization: [Project Principles](PROJECT_PRINCIPLES.md). This document is a design proposal, not evidence of an implemented capability or a commitment to the current milestone.

## 1. Two separate goals

The design distinguishes:

1. **Optional computation sharing** — eligible clients may perform explicitly delegated, verifiable work to reduce host CPU pressure.
2. **Client-side environment caching** — clients request and cache nearby world/environment data so their own rendering can use local data and the host does not repeatedly transmit the same content.

These are different systems with different permissions, data, and failure behavior.

## 2. Authoritative save ownership

The host owner must retain the complete authoritative game save. Other players' devices must never become a critical dependency for the host's only complete save.

Client-side copies are primarily working caches for local presentation and resource delivery, not the permanent authoritative backup.

## 3. Client-requested environment data

The client requests data for its nearby or relevant world region. The host checks access and world/session permissions, then returns the permitted data.

The design should avoid indiscriminate host push of every region. Requests and responses should support prioritization, cancellation, version checks, and incremental updates.

## 4. Invisible adaptive transfer

The intended experience is background transfer with minimal interruption:

- Predict likely nearby needs, but do not assume the player follows a fixed route.
- Download useful resources before they are urgently needed when confidence and network conditions justify it.
- Prefer local cached data when valid.
- If the player turns around, cancel or deprioritize unfinished low-priority transfers for the old direction.
- Retain already downloaded content when it remains useful.
- Raise priority for the new direction.
- Reduce speculative prefetching when movement is unpredictable.
- Adapt to network quality, device performance, and memory/storage pressure.

## 5. Computation allocation

The scheduler may evaluate eligible clients using several factors:

- Network distance: measured latency/communication cost between client and host.
- World-space distance: distance between the client/player's current world position and the region or task being computed.
- Device capability: available CPU, memory, and other relevant resources.
- Software/core version compatibility.
- Stability and recent reliability.
- Task characteristics and expected data exchange.

These two meanings of “distance” must remain distinct. Network latency is not the same as in-world spatial distance.

Task-specific scoring is required. Frequent host communication favors low network latency; independent compute-heavy tasks favor capable devices; region-adjacent work may favor clients near the relevant world region.

An administrator may receive a small configurable priority adjustment, but task correctness and device reliability must be evaluated independently of role.

## 6. Dynamic reassignment

Client suitability should be re-evaluated periodically and when material conditions change. Keep a task on its current client when it remains suitable. Reassign only when the expected benefit exceeds migration cost and a configured threshold, preventing constant movement caused by tiny score changes.

## 7. Capacity planning: 100% + 25%

The proposed “125% total compute capacity” is a capacity-planning target:

- 100% represents expected normal workload capacity.
- An additional 25% represents reserve headroom for bursts, temporary node loss, or scheduling flexibility.

This does **not** mean devices should be driven at 125% utilization or continuously overloaded. Actual work must respect each device's consent, thermal/power limits, available resources, and host policy. The practical meaning of the reserve needs measurement and later tuning.

## 8. Client task trust

Delegated work is not authoritative merely because a client returns a result. The host must validate task identity, input version, output format, and task-specific invariants before accepting a result. Critical tasks may require recomputation, redundancy, or stronger verification.

The exact fault-tolerance and verification model remains open.
