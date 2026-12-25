---
name: runbook
description: Write an operational runbook that lets an on-call engineer diagnose and recover a service
  safely. Use when a service has recurring operational tasks; an incident requires steps under pressure;
  knowledge lives with one engineer.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: operations
  tags: operations, runbook, sre
---
# runbook

Write an operational runbook that lets an on-call engineer diagnose and recover a service safely.

## When to use

- A service has recurring operational tasks
- An incident requires steps under pressure
- Knowledge lives with one engineer

## Workflow

1. State the service, symptoms, prerequisites, access, and escalation path.
2. Give diagnosis commands with expected output and safety notes.
3. Write recovery steps with verification and rollback.
4. Test the runbook with someone who did not write it.

## Quality bar

- Commands are copy-pasteable and have expected results.
- Destructive steps require confirmation.
- A responder can tell whether recovery worked.

## Output

A tested runbook with symptoms, diagnosis, recovery, rollback, and escalation.

## Safety

Never put live credentials in a runbook. Mark commands that change production.

## Use it

```sh
powerup show runbook
powerup export skill runbook --output ./skills/runbook
```

## Related

- [`meeting-notes`](../meeting-notes/POWERUP.md) — Capture decisions, owners, deadlines, and open questions so a meeting produces action instead of a transcript.
- [`decision-log`](../decision-log/POWERUP.md) — Keep a lightweight log of decisions, context, alternatives, and review dates so teams stop relitigating.
- [`onboarding`](../onboarding/POWERUP.md) — Create a first-week onboarding path that gets a new teammate to a meaningful contribution quickly.
