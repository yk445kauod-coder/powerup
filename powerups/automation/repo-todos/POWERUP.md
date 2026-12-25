---
name: repo-todos
description: Scan a repository for TODO, FIXME, HACK, and XXX markers with a bounded output. Use when
  you need a quick technical-debt inventory; a handoff should list unfinished markers; you want an agent
  to find follow-up work in source.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: automation
  tags: automation, repo, todos, executable
---
# repo-todos

Scan a repository for TODO, FIXME, HACK, and XXX markers with a bounded output.

## When to use

- You need a quick technical-debt inventory
- A handoff should list unfinished markers
- You want an agent to find follow-up work in source

## Workflow

1. Run the tool from the repository root.
2. Group markers by path and assess whether each is still relevant.
3. Convert real work into issues with owners; delete stale markers.
4. Re-run after cleanup to confirm the inventory is smaller.

## Quality bar

- The output is bounded by the requested limit.
- Paths are relative to the repository root.
- No generated or vendored directory overwhelms the result.

## Output

A bounded list of source markers with file and line.

## Safety

Read-only scan. Do not run it in a directory containing secrets you are not allowed to inspect.

## Command

```sh
powerup run repo-todos
  --input limit=<integer>
```

This executable powerup is read-only unless the command itself changes state. Review the command before granting a writable sandbox.

## Related

- [`git-changelog`](../git-changelog/POWERUP.md) — Draft a changelog from recent Git history with a configurable commit count.
- [`file-inventory`](../file-inventory/POWERUP.md) — Print a bounded inventory of files up to two directories deep for a quick repository overview.
- [`dependency-report`](../dependency-report/POWERUP.md) — Summarize the direct dependency tree for Cargo or npm projects.
