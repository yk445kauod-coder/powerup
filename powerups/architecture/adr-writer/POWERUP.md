---
name: adr-writer
description: Record a durable architecture decision with context, alternatives, consequences, and review
  date. Use when a decision will constrain future work; a team keeps relitigating the same choice; a migration
  or dependency needs a written rationale.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: architecture
  tags: architecture, adr, decisions
---
# adr-writer

Record a durable architecture decision with context, alternatives, consequences, and review date.

## When to use

- A decision will constrain future work
- A team keeps relitigating the same choice
- A migration or dependency needs a written rationale

## Workflow

1. Give the ADR a short title and status: proposed, accepted, superseded, or rejected.
2. Capture context, constraints, and the forces that make the decision necessary.
3. List realistic alternatives and why each was not chosen.
4. State consequences, follow-ups, owner, and when the decision should be revisited.

## Quality bar

- The decision is understandable without the meeting.
- Trade-offs and negative consequences are included.
- Superseded decisions remain linked, not silently rewritten.

## Output

A short ADR in Markdown with status, context, decision, alternatives, and consequences.

## Safety

Do not record private customer details or unverified assumptions as facts.

## Use it

```sh
powerup show adr-writer
powerup export skill adr-writer --output ./skills/adr-writer
```

## Related

- [`system-design`](../system-design/POWERUP.md) — Turn a product requirement into a small, operable system design with explicit trade-offs.
- [`api-design`](../api-design/POWERUP.md) — Design an HTTP, RPC, or library API that is predictable, versionable, and hard to misuse.
- [`scalability-review`](../scalability-review/POWERUP.md) — Find the real bottleneck in a system and propose measured, reversible scaling work.
