---
name: code-review
description: Review a change like a careful senior engineer, with evidence and a clear merge verdict.
  Use when a pull request, commit range, or working-tree diff needs review; a risky refactor needs a second
  pair of eyes; you need to separate blocking defects from optional polish.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: engineering
  tags: coding, review, git
---
# code-review

Review a change like a careful senior engineer, with evidence and a clear merge verdict.

## When to use

- A pull request, commit range, or working-tree diff needs review
- A risky refactor needs a second pair of eyes
- You need to separate blocking defects from optional polish

## Workflow

1. Read the diff and the surrounding code, then identify the behavior the change is meant to alter.
2. Trace error paths, boundaries, data loss, concurrency, and compatibility before style.
3. Run the smallest relevant checks or tests and record exactly what was executed.
4. Report only defects with a file, a line, and a concrete failure mode; separate blocking from non-blocking findings.

## Quality bar

- Every blocking finding explains impact and a fix.
- Tests or commands are named, not implied.
- The verdict is one of ship, fix-then-ship, or needs-discussion.

## Output

A review with BLOCKING, NON-BLOCKING, and VERDICT sections.

## Safety

Do not paste secrets or customer data into the review. Use `git diff` and read-only commands unless the user authorizes changes.

## Use it

```sh
powerup show code-review
powerup export skill code-review --output ./skills/code-review
```

## References

- `references/checklist.md` — blocking review prompts.
- `scripts/changed-files.sh` — list changed paths without printing contents.

## Related

- [`debugging`](../debugging/POWERUP.md) — Find the root cause of a bug before proposing a fix, using a reproducible failure and a short hypothesis loop.
- [`refactoring`](../refactoring/POWERUP.md) — Improve structure without changing behavior, with a safety net and reviewable steps.
- [`testing-strategy`](../testing-strategy/POWERUP.md) — Design a test pyramid that catches real failures without turning the suite into a maintenance burden.
