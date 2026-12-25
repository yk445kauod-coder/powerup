---
name: eval-plan
description: Build an evaluation that measures whether an AI feature is correct, safe, and useful for
  its real users. Use when an LLM feature is about to ship; prompt or model changes need a regression
  gate; stakeholders ask for a quality score without a definition.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: ai
  tags: ai, evaluation, quality
---
# eval-plan

Build an evaluation that measures whether an AI feature is correct, safe, and useful for its real users.

## When to use

- An llm feature is about to ship
- Prompt or model changes need a regression gate
- Stakeholders ask for a quality score without a definition

## Workflow

1. Define the user task, failure categories, and the decision the eval will support.
2. Create a representative, versioned dataset with hard negatives and edge cases.
3. Choose deterministic checks, rubric grading, and human review where judgment is required.
4. Set pass thresholds, compare against a baseline, and track regressions over time.

## Quality bar

- Metrics map to user-visible failure modes.
- The dataset is independent from prompt examples.
- Results include uncertainty, slices, and cost or latency.

## Output

An eval plan, dataset schema, rubric, baseline, and release gate.

## Safety

Do not include personal or confidential data in eval fixtures. Do not optimize solely for a single aggregate score.

## Use it

```sh
powerup show eval-plan
powerup export skill eval-plan --output ./skills/eval-plan
```

## References

- `references/rubric.md` — scoring dimensions and safety rule.

## Related

- [`prompt-engineering`](../prompt-engineering/POWERUP.md) — Write prompts that specify role, task, context, constraints, evidence, and output shape without brittle shortcuts.
- [`rag-design`](../rag-design/POWERUP.md) — Design retrieval-augmented generation that cites sources, handles missing evidence, and stays fresh.
- [`agent-design`](../agent-design/POWERUP.md) — Design an agent with explicit tools, state, permissions, stop conditions, and human checkpoints.
