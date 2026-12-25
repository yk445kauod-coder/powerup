---
name: api-design
description: Design an HTTP, RPC, or library API that is predictable, versionable, and hard to misuse.
  Use when a new endpoint or public function will be consumed by other teams; an API is inconsistent,
  ambiguous, or hard to evolve; you need to review naming, errors, pagination, and compatibility.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: architecture
  tags: api, architecture, contracts
---
# api-design

Design an HTTP, RPC, or library API that is predictable, versionable, and hard to misuse.

## When to use

- A new endpoint or public function will be consumed by other teams
- An api is inconsistent, ambiguous, or hard to evolve
- You need to review naming, errors, pagination, and compatibility

## Workflow

1. Identify callers, core resources, operations, and the smallest useful response.
2. Define naming, types, errors, pagination, idempotency, and authorization behavior.
3. Specify versioning, deprecation, limits, and observability.
4. Write examples and a contract test for the critical path.

## Quality bar

- A caller can predict success and failure shapes.
- Errors are machine-readable and actionable.
- The design has a compatibility and migration story.

## Output

An API contract with examples, error model, compatibility rules, and open questions.

## Safety

Do not expose internal identifiers or secrets without a reason. Do not break published contracts without a deprecation path.

## Use it

```sh
powerup show api-design
powerup export skill api-design --output ./skills/api-design
```

## Related

- [`system-design`](../system-design/POWERUP.md) — Turn a product requirement into a small, operable system design with explicit trade-offs.
- [`adr-writer`](../adr-writer/POWERUP.md) — Record a durable architecture decision with context, alternatives, consequences, and review date.
- [`scalability-review`](../scalability-review/POWERUP.md) — Find the real bottleneck in a system and propose measured, reversible scaling work.
