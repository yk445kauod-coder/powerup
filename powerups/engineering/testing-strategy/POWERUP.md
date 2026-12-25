---
name: testing-strategy
description: Design a test pyramid that catches real failures without turning the suite into a maintenance
  burden. Use when a feature or service has weak, slow, or flaky coverage; you need to decide what to
  test at unit, integration, and end-to-end levels; a bug escaped and the missing test is unclear.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: engineering
  tags: testing, quality, ci
---
# testing-strategy

Design a test pyramid that catches real failures without turning the suite into a maintenance burden.

## When to use

- A feature or service has weak, slow, or flaky coverage
- You need to decide what to test at unit, integration, and end-to-end levels
- A bug escaped and the missing test is unclear

## Workflow

1. List the risks and user-visible behaviors that matter most.
2. Map each risk to the cheapest test level that can detect it.
3. Specify fixtures, fakes, and deterministic data; avoid mocking the code under test.
4. Define what runs locally, in CI, and on a schedule, plus how flakiness is handled.

## Quality bar

- Each critical behavior has at least one test at an appropriate level.
- Tests assert observable outcomes, not implementation details.
- Runtime and flake budget are explicit.

## Output

A prioritized test plan with concrete cases and a CI execution policy.

## Safety

Do not claim coverage without running the suite. Never add tests that depend on real credentials.

## Use it

```sh
powerup show testing-strategy
powerup export skill testing-strategy --output ./skills/testing-strategy
```

## Related

- [`code-review`](../code-review/POWERUP.md) — Review a change like a careful senior engineer, with evidence and a clear merge verdict.
- [`debugging`](../debugging/POWERUP.md) — Find the root cause of a bug before proposing a fix, using a reproducible failure and a short hypothesis loop.
- [`refactoring`](../refactoring/POWERUP.md) — Improve structure without changing behavior, with a safety net and reviewable steps.
