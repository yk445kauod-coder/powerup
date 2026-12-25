---
name: research-brief
description: Turn an open question into a focused brief with sources, scope, and a decision-ready synthesis.
  Use when a team needs context before a decision; a topic is broad and sources conflict; you need a shareable
  brief rather than a link dump.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: research
  tags: research, brief, analysis
---
# research-brief

Turn an open question into a focused brief with sources, scope, and a decision-ready synthesis.

## When to use

- A team needs context before a decision
- A topic is broad and sources conflict
- You need a shareable brief rather than a link dump

## Workflow

1. State the decision, audience, questions, scope, and deadline.
2. Gather primary and reputable secondary sources; record dates and bias.
3. Separate facts, interpretations, and open questions.
4. Synthesize implications and recommend next steps with confidence levels.

## Quality bar

- Every material claim has a source and date.
- The brief answers the decision, not every adjacent question.
- Conflicting evidence is surfaced, not averaged away.

## Output

A brief with executive summary, findings, evidence, caveats, and next steps.

## Safety

Do not fabricate citations. Avoid confidential or personal data in public briefs.

## Use it

```sh
powerup show research-brief
powerup export skill research-brief --output ./skills/research-brief
```

## Related

- [`competitive-analysis`](../competitive-analysis/POWERUP.md) — Compare alternatives on the dimensions that matter to a real buyer or user decision.
- [`fact-check`](../fact-check/POWERUP.md) — Verify factual claims in a draft against primary sources and label uncertainty precisely.
- [`literature-review`](../literature-review/POWERUP.md) — Survey a technical or academic topic with a reproducible search, synthesis, and gap analysis.
