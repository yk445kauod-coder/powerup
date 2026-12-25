---
name: dependency-report
description: Summarize the direct dependency tree for Cargo or npm projects. Use when you need a quick
  dependency overview before an audit; an agent should know the project ecosystem; you want to spot an
  empty or unexpected manifest.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: automation
  tags: automation, dependencies, cargo, npm, executable
---
# dependency-report

Summarize the direct dependency tree for Cargo or npm projects.

## When to use

- You need a quick dependency overview before an audit
- An agent should know the project ecosystem
- You want to spot an empty or unexpected manifest

## Workflow

1. Run from the project root.
2. Use the output as an entry point, then run the real audit tool.
3. Check lockfiles and versions before recommending upgrades.
4. Record the ecosystem and command used.

## Quality bar

- The correct manifest was detected.
- The output is bounded to direct dependencies.
- Unsupported projects fail clearly instead of pretending to succeed.

## Output

A direct dependency summary or a clear unsupported-project error.

## Safety

Read-only commands. Do not install or upgrade dependencies automatically.

## Command

```sh
powerup run dependency-report
```

This executable powerup is read-only unless the command itself changes state. Review the command before granting a writable sandbox.

## Related

- [`git-changelog`](../git-changelog/POWERUP.md) — Draft a changelog from recent Git history with a configurable commit count.
- [`repo-todos`](../repo-todos/POWERUP.md) — Scan a repository for TODO, FIXME, HACK, and XXX markers with a bounded output.
- [`file-inventory`](../file-inventory/POWERUP.md) — Print a bounded inventory of files up to two directories deep for a quick repository overview.
