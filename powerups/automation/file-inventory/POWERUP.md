---
name: file-inventory
description: Print a bounded inventory of files up to two directories deep for a quick repository overview.
  Use when you need a quick map of a small repository; an agent should understand the top-level layout
  before editing; you want to spot unexpected generated files.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: automation
  tags: automation, repo, files, executable
---
# file-inventory

Print a bounded inventory of files up to two directories deep for a quick repository overview.

## When to use

- You need a quick map of a small repository
- An agent should understand the top-level layout before editing
- You want to spot unexpected generated files

## Workflow

1. Run from the repository root.
2. Read the result as a starting map, not a complete dependency graph.
3. Open the important manifests and README next.
4. Remove generated or accidental files from the working tree.

## Quality bar

- The output is sorted and bounded.
- Hidden VCS internals do not dominate the view.
- The inventory is not treated as a security audit.

## Output

A sorted, bounded list of repository files.

## Safety

Read-only scan. Do not expose private filenames from an unauthorized directory.

## Command

```sh
powerup run file-inventory
  --input limit=<integer>
```

This executable powerup is read-only unless the command itself changes state. Review the command before granting a writable sandbox.

## Related

- [`git-changelog`](../git-changelog/POWERUP.md) — Draft a changelog from recent Git history with a configurable commit count.
- [`repo-todos`](../repo-todos/POWERUP.md) — Scan a repository for TODO, FIXME, HACK, and XXX markers with a bounded output.
- [`dependency-report`](../dependency-report/POWERUP.md) — Summarize the direct dependency tree for Cargo or npm projects.
