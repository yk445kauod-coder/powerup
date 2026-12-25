---
name: decision-log
description: Keep a lightweight log of decisions, context, alternatives, and review dates so teams stop
  relitigating. Use when a team repeats the same debate; a decision needs context months later; ownership
  or assumptions changed.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: operations
  tags: operations, decisions, documentation
---
# decision-log

Keep a lightweight log of decisions, context, alternatives, and review dates so teams stop relitigating.

## When to use

- A team repeats the same debate
- A decision needs context months later
- Ownership or assumptions changed

## Workflow

1. Give the decision a stable ID, date, owner, and status.
2. Record the problem, constraints, alternatives, and why this choice won.
3. State consequences, affected teams, and follow-up actions.
4. Set a review date or a trigger for reopening.

## Quality bar

- A reader can understand the decision without the meeting.
- The owner and review trigger are explicit.
- Superseded entries are linked.

## Output

A decision-log entry with context, alternatives, outcome, and review.

## Safety

Do not store secrets or personal data in shared logs.

## Use it

```sh
powerup show decision-log
powerup export skill decision-log --output ./skills/decision-log
```

## Related

- [`meeting-notes`](../meeting-notes/POWERUP.md) — Capture decisions, owners, deadlines, and open questions so a meeting produces action instead of a transcript.
- [`runbook`](../runbook/POWERUP.md) — Write an operational runbook that lets an on-call engineer diagnose and recover a service safely.
- [`onboarding`](../onboarding/POWERUP.md) — Create a first-week onboarding path that gets a new teammate to a meaningful contribution quickly.
