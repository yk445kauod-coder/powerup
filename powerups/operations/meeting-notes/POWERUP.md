---
name: meeting-notes
description: Capture decisions, owners, deadlines, and open questions so a meeting produces action instead
  of a transcript. Use when a decision meeting needs a durable record; discussion is long but outcomes
  are unclear; multiple teams need the same follow-up.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: operations
  tags: operations, meetings, notes
---
# meeting-notes

Capture decisions, owners, deadlines, and open questions so a meeting produces action instead of a transcript.

## When to use

- A decision meeting needs a durable record
- Discussion is long but outcomes are unclear
- Multiple teams need the same follow-up

## Workflow

1. Record the purpose, attendees, and decisions first.
2. Capture action items with a single owner and a date.
3. Separate decisions, proposals, and unresolved questions.
4. Send a concise summary that people can scan in under a minute.

## Quality bar

- Every action has an owner and a due date.
- Decisions are distinguishable from discussion.
- Sensitive information is minimized.

## Output

A short note with decisions, actions, owners, dates, and open questions.

## Safety

Do not record confidential details in a broad channel without permission.

## Use it

```sh
powerup show meeting-notes
powerup export skill meeting-notes --output ./skills/meeting-notes
```

## Related

- [`decision-log`](../decision-log/POWERUP.md) — Keep a lightweight log of decisions, context, alternatives, and review dates so teams stop relitigating.
- [`runbook`](../runbook/POWERUP.md) — Write an operational runbook that lets an on-call engineer diagnose and recover a service safely.
- [`onboarding`](../onboarding/POWERUP.md) — Create a first-week onboarding path that gets a new teammate to a meaningful contribution quickly.
