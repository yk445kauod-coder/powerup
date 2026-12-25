---
name: test-review
description: Review tests for whether they would catch the failure they claim to prevent. Use when a test
  suite is green but bugs escape; tests are slow, flaky, or coupled to implementation; reviewers cannot
  tell what a test protects.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: quality
  tags: quality, testing, review
---
# test-review

Review tests for whether they would catch the failure they claim to prevent.

## When to use

- A test suite is green but bugs escape
- Tests are slow, flaky, or coupled to implementation
- Reviewers cannot tell what a test protects

## Workflow

1. Read each test name and identify the behavior it protects.
2. Check arrange/act/assert clarity, determinism, and failure messages.
3. Look for missing negative, boundary, and regression cases.
4. Run the test against a deliberate bug where practical.

## Quality bar

- A failing assertion explains what broke.
- The test fails for the right reason before the fix.
- No sleeps or external services are needed for a unit test.

## Output

A test review with missing cases and concrete rewrites.

## Safety

Do not add tests that depend on secrets or production data.

## Use it

```sh
powerup show test-review
powerup export skill test-review --output ./skills/test-review
```

## Related

- [`performance-review`](../performance-review/POWERUP.md) — Measure user-facing performance, locate the bottleneck, and improve it without guessing.
- [`observability-review`](../observability-review/POWERUP.md) — Review logs, metrics, traces, and alerts for the questions an operator will ask during an incident.
- [`postmortem`](../postmortem/POWERUP.md) — Write a blameless postmortem that explains impact, causes, detection, response, and durable follow-ups.
