---
name: prd-writer
description: Write a product requirements document that makes the problem, users, scope, and success measurable.
  Use when a team is starting a feature or product slice; stakeholders disagree about what problem is
  being solved; engineering needs clear scope without a design-by-committee document.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: product
  tags: product, prd, planning
---
# prd-writer

Write a product requirements document that makes the problem, users, scope, and success measurable.

## When to use

- A team is starting a feature or product slice
- Stakeholders disagree about what problem is being solved
- Engineering needs clear scope without a design-by-committee document

## Workflow

1. State the user, problem, evidence, and why now in plain language.
2. Define goals, non-goals, user stories, constraints, and the smallest valuable slice.
3. Specify success metrics, instrumentation, risks, and launch dependencies.
4. List open questions with owners and a decision date.

## Quality bar

- A new teammate can explain the feature after reading it once.
- Success and non-goals are measurable and explicit.
- Every requirement has a user or business reason.

## Output

A concise PRD with problem, users, goals, scope, requirements, metrics, and open questions.

## Safety

Do not invent user evidence. Mark assumptions and decisions separately.

## Use it

```sh
powerup show prd-writer
powerup export skill prd-writer --output ./skills/prd-writer
```

## Related

- [`user-research`](../user-research/POWERUP.md) — Plan and synthesize user research that answers a decision, not a curiosity.
- [`prioritization`](../prioritization/POWERUP.md) — Prioritize a backlog with explicit impact, confidence, effort, risk, and opportunity cost.
- [`launch-plan`](../launch-plan/POWERUP.md) — Coordinate a launch across product, engineering, support, marketing, and risk with a rollback path.
