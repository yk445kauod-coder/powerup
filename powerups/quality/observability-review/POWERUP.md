---
name: observability-review
description: Review logs, metrics, traces, and alerts for the questions an operator will ask during an
  incident. Use when a service is hard to debug in production; alerts are noisy or missing; you need to
  know whether a rollout is healthy.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: quality
  tags: quality, observability, sre
---
# observability-review

Review logs, metrics, traces, and alerts for the questions an operator will ask during an incident.

## When to use

- A service is hard to debug in production
- Alerts are noisy or missing
- You need to know whether a rollout is healthy

## Workflow

1. List the user journeys and the failures operators must distinguish.
2. Check structured logs, correlation IDs, metrics, traces, and dashboards for coverage.
3. Tie alerts to symptoms and runbooks, not every internal event.
4. Test the signals with a safe failure or staging exercise.

## Quality bar

- An operator can tell whether users are affected.
- Logs do not contain secrets or high-cardinality noise.
- Every page has an owner and a first action.

## Output

An observability gap list with concrete signals and alert changes.

## Safety

Do not add sensitive payloads to logs. Do not page on non-actionable events.

## Use it

```sh
powerup show observability-review
powerup export skill observability-review --output ./skills/observability-review
```

## Related

- [`test-review`](../test-review/POWERUP.md) — Review tests for whether they would catch the failure they claim to prevent.
- [`performance-review`](../performance-review/POWERUP.md) — Measure user-facing performance, locate the bottleneck, and improve it without guessing.
- [`postmortem`](../postmortem/POWERUP.md) — Write a blameless postmortem that explains impact, causes, detection, response, and durable follow-ups.
