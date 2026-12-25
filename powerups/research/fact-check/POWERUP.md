---
name: fact-check
description: Verify factual claims in a draft against primary sources and label uncertainty precisely.
  Use when a document contains numbers, quotes, or causal claims; a public release needs a final accuracy
  pass; sources are secondary, stale, or contradictory.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: research
  tags: research, fact-check, writing
---
# fact-check

Verify factual claims in a draft against primary sources and label uncertainty precisely.

## When to use

- A document contains numbers, quotes, or causal claims
- A public release needs a final accuracy pass
- Sources are secondary, stale, or contradictory

## Workflow

1. Extract each checkable claim and its implied scope.
2. Find the strongest primary source and record publication date and method.
3. Compare the claim to the source; check units, time period, sample, and wording.
4. Mark verified, partly true, unsupported, or false, with a corrected sentence.

## Quality bar

- Every claim has a source and a date.
- Quotes preserve meaning and context.
- Uncertainty is stated instead of smoothed over.

## Output

A claim table with verdicts, sources, and corrected wording.

## Safety

Do not invent sources or present correlation as causation.

## Use it

```sh
powerup show fact-check
powerup export skill fact-check --output ./skills/fact-check
```

## Related

- [`research-brief`](../research-brief/POWERUP.md) — Turn an open question into a focused brief with sources, scope, and a decision-ready synthesis.
- [`competitive-analysis`](../competitive-analysis/POWERUP.md) — Compare alternatives on the dimensions that matter to a real buyer or user decision.
- [`literature-review`](../literature-review/POWERUP.md) — Survey a technical or academic topic with a reproducible search, synthesis, and gap analysis.
