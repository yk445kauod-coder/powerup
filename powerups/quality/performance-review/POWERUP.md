---
name: performance-review
description: Measure user-facing performance, locate the bottleneck, and improve it without guessing.
  Use when a page, API, or job is slower than its budget; users report lag on real devices; a change may
  introduce a regression.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: quality
  tags: quality, performance, profiling
---
# performance-review

Measure user-facing performance, locate the bottleneck, and improve it without guessing.

## When to use

- A page, api, or job is slower than its budget
- Users report lag on real devices
- A change may introduce a regression

## Workflow

1. Define the metric, percentile, device, network, and budget.
2. Measure baseline with a reproducible workload.
3. Profile CPU, memory, I/O, network, and rendering to find the dominant cost.
4. Fix the largest cause, remeasure, and add a guardrail.

## Quality bar

- The budget is tied to user experience, not a vanity score.
- Before/after measurements use the same method.
- A regression check or alert protects the improvement.

## Output

A baseline, profile evidence, fix, and before/after report.

## Safety

Do not load-test systems you do not own. Stop if error or latency budgets are exceeded.

## Use it

```sh
powerup show performance-review
powerup export skill performance-review --output ./skills/performance-review
```

## Related

- [`test-review`](../test-review/POWERUP.md) — Review tests for whether they would catch the failure they claim to prevent.
- [`observability-review`](../observability-review/POWERUP.md) — Review logs, metrics, traces, and alerts for the questions an operator will ask during an incident.
- [`postmortem`](../postmortem/POWERUP.md) — Write a blameless postmortem that explains impact, causes, detection, response, and durable follow-ups.
