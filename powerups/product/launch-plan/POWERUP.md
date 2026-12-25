---
name: launch-plan
description: Coordinate a launch across product, engineering, support, marketing, and risk with a rollback
  path. Use when a feature is ready for external users; a launch has multiple teams and dependencies;
  you need a staged rollout and incident plan.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: product
  tags: product, launch, gtm
---
# launch-plan

Coordinate a launch across product, engineering, support, marketing, and risk with a rollback path.

## When to use

- A feature is ready for external users
- A launch has multiple teams and dependencies
- You need a staged rollout and incident plan

## Workflow

1. Define audience, value, launch tier, success metrics, and go/no-go criteria.
2. List dependencies, owners, support materials, docs, pricing, and legal checks.
3. Plan staged rollout, monitoring, feedback capture, and rollback.
4. Run a pre-launch review and assign a single incident owner for launch day.

## Quality bar

- Go/no-go criteria are observable before launch.
- Support and docs are ready before users arrive.
- Rollback and communication paths are tested.

## Output

A launch checklist with owners, dates, risks, metrics, and rollback criteria.

## Safety

Do not announce external dates before dependencies are confirmed.

## Use it

```sh
powerup show launch-plan
powerup export skill launch-plan --output ./skills/launch-plan
```

## Related

- [`prd-writer`](../prd-writer/POWERUP.md) — Write a product requirements document that makes the problem, users, scope, and success measurable.
- [`user-research`](../user-research/POWERUP.md) — Plan and synthesize user research that answers a decision, not a curiosity.
- [`prioritization`](../prioritization/POWERUP.md) — Prioritize a backlog with explicit impact, confidence, effort, risk, and opportunity cost.
