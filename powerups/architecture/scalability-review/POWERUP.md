---
name: scalability-review
description: Find the real bottleneck in a system and propose measured, reversible scaling work. Use when
  traffic, data, or latency is approaching a known limit; a system needs a capacity plan; an architecture
  review is full of guesses instead of measurements.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: architecture
  tags: scalability, performance, architecture
---
# scalability-review

Find the real bottleneck in a system and propose measured, reversible scaling work.

## When to use

- Traffic, data, or latency is approaching a known limit
- A system needs a capacity plan
- An architecture review is full of guesses instead of measurements

## Workflow

1. State current load, growth, latency targets, and the user-visible failure threshold.
2. Measure the bottleneck across CPU, memory, I/O, network, locks, and downstream calls.
3. Evaluate caching, partitioning, batching, backpressure, and horizontal scaling in cost order.
4. Define the experiment, rollback, and guardrail metrics before changing the system.

## Quality bar

- The recommendation follows from measured evidence.
- The plan names the first bottleneck and the next one.
- Capacity headroom and failure behavior are explicit.

## Output

A bottleneck analysis, ranked options, and a reversible rollout plan.

## Safety

Do not benchmark production with unsafe load. Agree on a load budget and abort criteria first.

## Use it

```sh
powerup show scalability-review
powerup export skill scalability-review --output ./skills/scalability-review
```

## Related

- [`system-design`](../system-design/POWERUP.md) — Turn a product requirement into a small, operable system design with explicit trade-offs.
- [`adr-writer`](../adr-writer/POWERUP.md) — Record a durable architecture decision with context, alternatives, consequences, and review date.
- [`api-design`](../api-design/POWERUP.md) — Design an HTTP, RPC, or library API that is predictable, versionable, and hard to misuse.
