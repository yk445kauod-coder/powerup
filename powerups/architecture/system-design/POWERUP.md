---
name: system-design
description: Turn a product requirement into a small, operable system design with explicit trade-offs.
  Use when a new service or major capability needs a design; a diagram exists but risks and boundaries
  are unclear; teams disagree about ownership or failure behavior.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: architecture
  tags: architecture, systems, scalability
---
# system-design

Turn a product requirement into a small, operable system design with explicit trade-offs.

## When to use

- A new service or major capability needs a design
- A diagram exists but risks and boundaries are unclear
- Teams disagree about ownership or failure behavior

## Workflow

1. State users, use cases, load, latency, availability, and data sensitivity.
2. Draw the smallest component and data-flow view that explains the system.
3. Name failure modes, consistency choices, operational ownership, and migration path.
4. Record alternatives and the reasons they lost.

## Quality bar

- Every component has an owner and a clear responsibility.
- Failure and retry behavior is specified, not implied.
- Non-goals and assumptions are explicit.

## Output

A one-page design with context, components, data flow, risks, alternatives, and rollout.

## Safety

Do not design around hypothetical scale that the requirements do not support.

## Use it

```sh
powerup show system-design
powerup export skill system-design --output ./skills/system-design
```

## Related

- [`adr-writer`](../adr-writer/POWERUP.md) — Record a durable architecture decision with context, alternatives, consequences, and review date.
- [`api-design`](../api-design/POWERUP.md) — Design an HTTP, RPC, or library API that is predictable, versionable, and hard to misuse.
- [`scalability-review`](../scalability-review/POWERUP.md) — Find the real bottleneck in a system and propose measured, reversible scaling work.
