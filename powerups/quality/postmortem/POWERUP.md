---
name: postmortem
description: Write a blameless postmortem that explains impact, causes, detection, response, and durable
  follow-ups. Use when an incident has been mitigated; a near miss revealed a dangerous gap; the team
  needs to learn without assigning blame.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: quality
  tags: quality, postmortem, sre
---
# postmortem

Write a blameless postmortem that explains impact, causes, detection, response, and durable follow-ups.

## When to use

- An incident has been mitigated
- A near miss revealed a dangerous gap
- The team needs to learn without assigning blame

## Workflow

1. Record impact, timeline, detection, response, and recovery with evidence.
2. Distinguish contributing causes from a single root cause.
3. Identify what made detection and recovery slow.
4. Assign follow-ups with owners, dates, and verification.

## Quality bar

- The timeline is factual and timezone-aware.
- Actions address system conditions, not individual blame.
- Follow-ups have owners and a review date.

## Output

A blameless postmortem with timeline, causes, and tracked actions.

## Safety

Redact personal data and credentials. Do not publish customer-identifying details.

## Use it

```sh
powerup show postmortem
powerup export skill postmortem --output ./skills/postmortem
```

## Related

- [`test-review`](../test-review/POWERUP.md) — Review tests for whether they would catch the failure they claim to prevent.
- [`performance-review`](../performance-review/POWERUP.md) — Measure user-facing performance, locate the bottleneck, and improve it without guessing.
- [`observability-review`](../observability-review/POWERUP.md) — Review logs, metrics, traces, and alerts for the questions an operator will ask during an incident.
