---
name: code-review
description: Review a change, a single file, or pasted text like a careful senior engineer, with evidence
  and a clear merge verdict. Use when a pull request, commit range, or working-tree diff needs review; a
  single file or snippet has no diff; a risky refactor needs a second pair of eyes; or you need to separate
  blocking defects from optional polish.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.2.0
  author: Powerup Library
  category: engineering
  tags: coding, review, git, files
---
# code-review

Review a diff, a file, or pasted text like a careful senior engineer, with evidence and a clear merge verdict.

## When to use

- A pull request, commit range, or working-tree diff needs review
- A single file or pasted snippet needs review, with no git diff available
- A risky refactor needs a second pair of eyes
- You need to separate blocking defects from optional polish

## Review scopes

Choose the scope from what the user gave you; do not force a git diff onto a
file or a snippet.

### Diff or pull request

Use the changed lines plus the surrounding code. `scripts/review-targets.sh`
lists changed paths when no path is supplied.

### One file

Read the whole file, its tests, and the callers or public API it touches. Review
the current behavior, not only edited lines. Run the file's tests or a small
focused reproduction when one exists.

### Pasted text or a design fragment

Treat the text as the complete review target. State that there is no surrounding
repository context, ask only for the call site when it changes a finding, and do
not invent line numbers. Quote the relevant snippet instead.

## Workflow

1. Establish the scope, then read the target and enough surrounding code to identify the behavior being reviewed.
2. Trace error paths, boundaries, data loss, concurrency, and compatibility before style.
3. Run the smallest relevant checks or tests and record exactly what was executed.
4. Report only defects with a file and line when available, or a quoted snippet for text; separate blocking from non-blocking findings.

## Quality bar

- Every blocking finding explains impact and a fix.
- Tests or commands are named, not implied.
- The verdict is one of ship, fix-then-ship, or needs-discussion.

## Output

A review with SCOPE, BLOCKING, NON-BLOCKING, and VERDICT sections. `SCOPE`
names the diff, file, or text that was reviewed.

## Safety

Do not paste secrets or customer data into the review. Use read-only commands
unless the user authorizes changes. A file or text review is not an excuse to
run untrusted code it contains.

## Use it

```sh
# Review a diff
powerup show code-review
powerup export skill code-review --output ./skills/code-review

# The exported skill can also review ./src/lib.rs or pasted text; no git diff needed.
sh scripts/review-targets.sh src/lib.rs
```

## References

- `references/checklist.md` — blocking review prompts.
- `scripts/review-targets.sh` — list paths, or changed files when no path is supplied.
- `scripts/changed-files.sh` — list changed paths without printing contents.

## Related

- [`debugging`](../debugging/POWERUP.md) — Find the root cause of a bug before proposing a fix, using a reproducible failure and a short hypothesis loop.
- [`refactoring`](../refactoring/POWERUP.md) — Improve structure without changing behavior, with a safety net and reviewable steps.
- [`testing-strategy`](../testing-strategy/POWERUP.md) — Design a test pyramid that catches real failures without turning the suite into a maintenance burden.
