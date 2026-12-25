---
name: code-review
description: Review a diff and report concrete, actionable defects. Use when a pull request or working tree needs review.
license: MIT
allowed-tools: Read Bash(git:*)
metadata:
  version: "0.1.0"
  tags: coding, review, git
---
# code-review

Review a change like a careful senior engineer. Prefer evidence over opinion.

## When to use it

Use this powerup when a pull request, commit range or working-tree diff needs review
before merge.

## Workflow

1. Read the diff and the surrounding code, not just the changed lines.
2. Run `scripts/changed-files.sh` if you need a quick list of touched paths.
3. Check correctness, error handling, security boundaries, data loss and backwards
   compatibility before style.
4. Report only defects you can explain with a file, a line and a concrete failure mode.
5. Separate blocking findings from optional suggestions. If there are no blocking
   findings, say so plainly.

## Output contract

```text
BLOCKING
- path:line — problem, impact, suggested fix

NON-BLOCKING
- path:line — suggestion

VERDICT
ship | fix-then-ship | needs-discussion
```

## References

- `references/checklist.md` contains the review checklist.
