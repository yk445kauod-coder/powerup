---
name: git-changelog
description: Draft a changelog from recent Git history with a configurable commit count. Use when you
  need a quick release or status draft from Git; a changelog is a raw commit list; you want an agent to
  start from real repository history.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: automation
  tags: automation, git, changelog, executable
---
# git-changelog

Draft a changelog from recent Git history with a configurable commit count.

## When to use

- You need a quick release or status draft from git
- A changelog is a raw commit list
- You want an agent to start from real repository history

## Workflow

1. Run the tool from the repository root with a small count.
2. Read the output and group changes by user impact.
3. Verify the commits, authors, and links before publishing.
4. Rewrite internal or noisy entries into user-facing language.

## Quality bar

- The command runs against the intended repository.
- Commit hashes remain available for traceability.
- No secret or customer data appears in the draft.

## Output

Recent one-line Git history for the requested count.

## Safety

Read-only Git command. Do not run it in a repository whose history you are not allowed to inspect.

## Command

```sh
powerup run git-changelog
  --input count=<integer>
```

This executable powerup is read-only unless the command itself changes state. Review the command before granting a writable sandbox.

## Related

- [`repo-todos`](../repo-todos/POWERUP.md) — Scan a repository for TODO, FIXME, HACK, and XXX markers with a bounded output.
- [`file-inventory`](../file-inventory/POWERUP.md) — Print a bounded inventory of files up to two directories deep for a quick repository overview.
- [`dependency-report`](../dependency-report/POWERUP.md) — Summarize the direct dependency tree for Cargo or npm projects.
