---
name: refactoring
description: Improve structure without changing behavior, with a safety net and reviewable steps. Use
  when code is hard to change, duplicated, or tangled but behavior must stay stable; a feature needs room
  before it can be added safely; you need to reduce risk before a larger migration.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: engineering
  tags: refactoring, maintainability, tests
---
# refactoring

Improve structure without changing behavior, with a safety net and reviewable steps.

## When to use

- Code is hard to change, duplicated, or tangled but behavior must stay stable
- A feature needs room before it can be added safely
- You need to reduce risk before a larger migration

## Workflow

1. Define the behavior that must not change and identify existing tests or add characterization tests.
2. Choose the smallest structural move that unlocks the goal, not a rewrite.
3. Refactor in small commits and run the test suite after each meaningful step.
4. Measure the result with the same checks used before the refactor.

## Quality bar

- Public behavior is unchanged unless explicitly listed.
- The diff is mostly moves, renames, or extraction, not hidden feature work.
- Rollback is simple and documented.

## Output

A sequence of safe refactors, before/after checks, and a list of behavior preserved.

## Safety

Avoid reformatting unrelated files. Do not refactor code you cannot test without saying so.

## Use it

```sh
powerup show refactoring
powerup export skill refactoring --output ./skills/refactoring
```

## Related

- [`code-review`](../code-review/POWERUP.md) — Review a change like a careful senior engineer, with evidence and a clear merge verdict.
- [`debugging`](../debugging/POWERUP.md) — Find the root cause of a bug before proposing a fix, using a reproducible failure and a short hypothesis loop.
- [`testing-strategy`](../testing-strategy/POWERUP.md) — Design a test pyramid that catches real failures without turning the suite into a maintenance burden.
