---
name: debugging
description: Find the root cause of a bug before proposing a fix, using a reproducible failure and a short
  hypothesis loop. Use when a failure is intermittent, surprising, or resistant to obvious fixes; a stack
  trace points at a symptom rather than a cause; you need a minimal reproduction that another person can
  run.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: engineering
  tags: debugging, reliability, testing
---
# debugging

Find the root cause of a bug before proposing a fix, using a reproducible failure and a short hypothesis loop.

## When to use

- A failure is intermittent, surprising, or resistant to obvious fixes
- A stack trace points at a symptom rather than a cause
- You need a minimal reproduction that another person can run

## Workflow

1. State the observed behavior, expected behavior, and smallest known reproduction.
2. List the most likely causes in order and design a check that separates them.
3. Instrument or bisect with the least invasive change; preserve the reproduction.
4. Fix the cause, add a regression test, and record the evidence that the fix works.

## Quality bar

- The reproduction fails before the fix and passes after it.
- The explanation names the causal mechanism, not just the changed line.
- No unrelated cleanup is mixed into the fix.

## Output

A root-cause report, a minimal reproduction, the fix, and a regression test.

## Safety

Do not run destructive or production commands while testing. Ask before changing shared data.

## Use it

```sh
powerup show debugging
powerup export skill debugging --output ./skills/debugging
```

## Related

- [`code-review`](../code-review/POWERUP.md) — Review a change like a careful senior engineer, with evidence and a clear merge verdict.
- [`refactoring`](../refactoring/POWERUP.md) — Improve structure without changing behavior, with a safety net and reviewable steps.
- [`testing-strategy`](../testing-strategy/POWERUP.md) — Design a test pyramid that catches real failures without turning the suite into a maintenance burden.
