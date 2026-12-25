---
name: onboarding
description: Create a first-week onboarding path that gets a new teammate to a meaningful contribution
  quickly. Use when a new teammate joins a project; setup steps are tribal knowledge; you need to reduce
  time to first useful change.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: operations
  tags: operations, onboarding, team
---
# onboarding

Create a first-week onboarding path that gets a new teammate to a meaningful contribution quickly.

## When to use

- A new teammate joins a project
- Setup steps are tribal knowledge
- You need to reduce time to first useful change

## Workflow

1. List prerequisites and a minimal setup that works on a clean machine.
2. Provide a guided first task with expected output and where to ask for help.
3. Explain architecture, ownership, rituals, and where decisions live.
4. Collect feedback after week one and remove stale steps.

## Quality bar

- A newcomer can run the project and tests without a shadow.
- The first task is real but low-risk.
- Owners and support channels are obvious.

## Output

An onboarding checklist, first-task guide, and feedback loop.

## Safety

Do not require broad production access for onboarding.

## Use it

```sh
powerup show onboarding
powerup export skill onboarding --output ./skills/onboarding
```

## Related

- [`meeting-notes`](../meeting-notes/POWERUP.md) — Capture decisions, owners, deadlines, and open questions so a meeting produces action instead of a transcript.
- [`decision-log`](../decision-log/POWERUP.md) — Keep a lightweight log of decisions, context, alternatives, and review dates so teams stop relitigating.
- [`runbook`](../runbook/POWERUP.md) — Write an operational runbook that lets an on-call engineer diagnose and recover a service safely.
