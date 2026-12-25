---
name: agent-design
description: Design an agent with explicit tools, state, permissions, stop conditions, and human checkpoints.
  Use when a workflow needs multi-step tool use rather than one completion; an agent can change files,
  money, or external systems; you need predictable failure and recovery behavior.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: ai
  tags: ai, agents, mcp
---
# agent-design

Design an agent with explicit tools, state, permissions, stop conditions, and human checkpoints.

## When to use

- A workflow needs multi-step tool use rather than one completion
- An agent can change files, money, or external systems
- You need predictable failure and recovery behavior

## Workflow

1. Define the goal, environment, tools, state, and what the agent must never do.
2. Specify permissions per tool, validation of inputs, and confirmation for risky actions.
3. Design loops, retries, timeouts, progress checks, and stop conditions.
4. Evaluate with realistic tasks, adversarial inputs, and a human handoff path.

## Quality bar

- Every tool has least-privilege access and a failure contract.
- The agent cannot loop forever or silently repeat a destructive action.
- A human can inspect state and take over at any checkpoint.

## Output

An agent specification with tool schemas, state machine, policies, and eval cases.

## Safety

Do not grant shell, network, or write access by default. Log decisions without secrets.

## Use it

```sh
powerup show agent-design
powerup export skill agent-design --output ./skills/agent-design
```

## Related

- [`prompt-engineering`](../prompt-engineering/POWERUP.md) — Write prompts that specify role, task, context, constraints, evidence, and output shape without brittle shortcuts.
- [`rag-design`](../rag-design/POWERUP.md) — Design retrieval-augmented generation that cites sources, handles missing evidence, and stays fresh.
- [`eval-plan`](../eval-plan/POWERUP.md) — Build an evaluation that measures whether an AI feature is correct, safe, and useful for its real users.
