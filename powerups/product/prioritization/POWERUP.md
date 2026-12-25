---
name: prioritization
description: Prioritize a backlog with explicit impact, confidence, effort, risk, and opportunity cost.
  Use when too many requests compete for one team; a roadmap needs a defensible order; stakeholders use
  urgency instead of evidence.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: product
  tags: product, prioritization, roadmap
---
# prioritization

Prioritize a backlog with explicit impact, confidence, effort, risk, and opportunity cost.

## When to use

- Too many requests compete for one team
- A roadmap needs a defensible order
- Stakeholders use urgency instead of evidence

## Workflow

1. List candidate outcomes and the user or business value each unlocks.
2. Estimate impact, confidence, effort, risk, and dependencies with ranges.
3. Choose a method appropriate to the decision; avoid fake precision.
4. Publish the order, the trade-offs, and what was deliberately not chosen.

## Quality bar

- Every ranked item has a reason and an owner.
- Dependencies and capacity are visible.
- The plan says what will slip if a new item is inserted.

## Output

A ranked backlog, scoring rationale, capacity view, and explicit non-goals.

## Safety

Do not use a score to hide a judgment call. Do not promise dates without capacity.

## Use it

```sh
powerup show prioritization
powerup export skill prioritization --output ./skills/prioritization
```

## Related

- [`prd-writer`](../prd-writer/POWERUP.md) — Write a product requirements document that makes the problem, users, scope, and success measurable.
- [`user-research`](../user-research/POWERUP.md) — Plan and synthesize user research that answers a decision, not a curiosity.
- [`launch-plan`](../launch-plan/POWERUP.md) — Coordinate a launch across product, engineering, support, marketing, and risk with a rollback path.
