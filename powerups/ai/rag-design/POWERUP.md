---
name: rag-design
description: Design retrieval-augmented generation that cites sources, handles missing evidence, and stays
  fresh. Use when an assistant must answer from a private or changing corpus; answers need citations and
  traceability; retrieval quality or stale chunks are causing wrong answers.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: ai
  tags: ai, rag, retrieval
---
# rag-design

Design retrieval-augmented generation that cites sources, handles missing evidence, and stays fresh.

## When to use

- An assistant must answer from a private or changing corpus
- Answers need citations and traceability
- Retrieval quality or stale chunks are causing wrong answers

## Workflow

1. Define the questions, corpus, freshness requirement, and acceptable failure behavior.
2. Choose chunking, metadata, embeddings, and hybrid retrieval with a baseline evaluation.
3. Design citation, access control, deduplication, and conflict handling.
4. Measure retrieval recall, answer faithfulness, latency, and cost; add a fallback for no evidence.

## Quality bar

- Every answer can point to the supporting passage.
- Access control is applied before retrieval, not only at display time.
- The system says it lacks evidence instead of guessing.

## Output

A retrieval design, evaluation set, citation contract, and operations plan.

## Safety

Do not index private data without permission. Remove secrets from logs and training sets.

## Use it

```sh
powerup show rag-design
powerup export skill rag-design --output ./skills/rag-design
```

## Related

- [`prompt-engineering`](../prompt-engineering/POWERUP.md) — Write prompts that specify role, task, context, constraints, evidence, and output shape without brittle shortcuts.
- [`agent-design`](../agent-design/POWERUP.md) — Design an agent with explicit tools, state, permissions, stop conditions, and human checkpoints.
- [`eval-plan`](../eval-plan/POWERUP.md) — Build an evaluation that measures whether an AI feature is correct, safe, and useful for its real users.
