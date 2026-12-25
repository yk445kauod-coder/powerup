---
name: literature-review
description: Survey a technical or academic topic with a reproducible search, synthesis, and gap analysis.
  Use when you need the state of the art before designing; a team is repeating known work; you need to
  identify gaps and conflicting results.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: research
  tags: research, literature, academic
---
# literature-review

Survey a technical or academic topic with a reproducible search, synthesis, and gap analysis.

## When to use

- You need the state of the art before designing
- A team is repeating known work
- You need to identify gaps and conflicting results

## Workflow

1. Define the question, inclusion criteria, databases, and search strings.
2. Screen results transparently and record why papers were excluded.
3. Extract methods, findings, limitations, and conflicts into a matrix.
4. Synthesize themes, quality of evidence, and open gaps without overclaiming.

## Quality bar

- The search is reproducible.
- Claims distinguish strong, weak, and preliminary evidence.
- Gaps follow from the evidence, not from a wish list.

## Output

A literature review with method, matrix, synthesis, limitations, and references.

## Safety

Respect copyright and licensing. Do not plagiarize or misquote.

## Use it

```sh
powerup show literature-review
powerup export skill literature-review --output ./skills/literature-review
```

## Related

- [`research-brief`](../research-brief/POWERUP.md) — Turn an open question into a focused brief with sources, scope, and a decision-ready synthesis.
- [`competitive-analysis`](../competitive-analysis/POWERUP.md) — Compare alternatives on the dimensions that matter to a real buyer or user decision.
- [`fact-check`](../fact-check/POWERUP.md) — Verify factual claims in a draft against primary sources and label uncertainty precisely.
