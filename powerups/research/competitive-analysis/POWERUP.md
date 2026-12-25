---
name: competitive-analysis
description: Compare alternatives on the dimensions that matter to a real buyer or user decision. Use
  when a product needs positioning or feature priorities; a market has many confusing alternatives; sales
  needs an honest comparison.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: research
  tags: research, competitive, product
---
# competitive-analysis

Compare alternatives on the dimensions that matter to a real buyer or user decision.

## When to use

- A product needs positioning or feature priorities
- A market has many confusing alternatives
- Sales needs an honest comparison

## Workflow

1. Define the buyer, use case, and decision criteria before choosing competitors.
2. Collect evidence from public docs, pricing, trials, and user reports with dates.
3. Compare capabilities, constraints, pricing, trust, and switching costs.
4. State where the product should differentiate and where parity is enough.

## Quality bar

- Criteria come from the customer decision, not a feature checklist.
- Claims are sourced and dated.
- The analysis names trade-offs and unknowns.

## Output

A comparison matrix, evidence notes, positioning implications, and gaps.

## Safety

Do not misrepresent competitors or use unverified claims.

## Use it

```sh
powerup show competitive-analysis
powerup export skill competitive-analysis --output ./skills/competitive-analysis
```

## Related

- [`research-brief`](../research-brief/POWERUP.md) — Turn an open question into a focused brief with sources, scope, and a decision-ready synthesis.
- [`fact-check`](../fact-check/POWERUP.md) — Verify factual claims in a draft against primary sources and label uncertainty precisely.
- [`literature-review`](../literature-review/POWERUP.md) — Survey a technical or academic topic with a reproducible search, synthesis, and gap analysis.
