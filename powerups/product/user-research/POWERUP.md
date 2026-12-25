---
name: user-research
description: Plan and synthesize user research that answers a decision, not a curiosity. Use when a product
  decision depends on user behavior or unmet needs; a team is guessing from internal opinions; you need
  to synthesize interviews without losing nuance.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: product
  tags: product, research, ux
---
# user-research

Plan and synthesize user research that answers a decision, not a curiosity.

## When to use

- A product decision depends on user behavior or unmet needs
- A team is guessing from internal opinions
- You need to synthesize interviews without losing nuance

## Workflow

1. Write the decision, research questions, participants, and method before recruiting.
2. Ask about past behavior and concrete examples; avoid leading questions.
3. Capture consent, anonymize notes, and separate observations from interpretation.
4. Synthesize patterns, contradictions, confidence, and implications for the decision.

## Quality bar

- Each research question maps to a decision.
- Quotes and observations are traceable to the method.
- The report distinguishes evidence from recommendation.

## Output

A research plan or synthesis with themes, evidence, limitations, and next decisions.

## Safety

Protect participant privacy and consent. Never pressure people or record without permission.

## Use it

```sh
powerup show user-research
powerup export skill user-research --output ./skills/user-research
```

## Related

- [`prd-writer`](../prd-writer/POWERUP.md) — Write a product requirements document that makes the problem, users, scope, and success measurable.
- [`prioritization`](../prioritization/POWERUP.md) — Prioritize a backlog with explicit impact, confidence, effort, risk, and opportunity cost.
- [`launch-plan`](../launch-plan/POWERUP.md) — Coordinate a launch across product, engineering, support, marketing, and risk with a rollback path.
