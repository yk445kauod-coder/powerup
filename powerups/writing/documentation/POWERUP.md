---
name: documentation
description: Build documentation that is easy to find, easy to trust, and easy to keep current. Use when
  a project has no onboarding path or scattered notes; docs are stale, duplicated, or contradictory; you
  need a docs structure and ownership model.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: writing
  tags: docs, writing, developer-experience
---
# documentation

Build documentation that is easy to find, easy to trust, and easy to keep current.

## When to use

- A project has no onboarding path or scattered notes
- Docs are stale, duplicated, or contradictory
- You need a docs structure and ownership model

## Workflow

1. Identify the reader journeys: first run, common task, troubleshooting, reference, and contribution.
2. Create a small information architecture with one source of truth per topic.
3. Write runnable examples and state prerequisites and expected output.
4. Add ownership, review triggers, link checks, and a deprecation path.

## Quality bar

- Every page has an audience and a job.
- Examples are executable and current.
- Owners and update triggers are visible.

## Output

A docs map, priority pages, templates, and maintenance rules.

## Safety

Do not publish internal credentials or private endpoints in public docs.

## Use it

```sh
powerup show documentation
powerup export skill documentation --output ./skills/documentation
```

## Related

- [`technical-writing`](../technical-writing/POWERUP.md) — Turn complex technical work into clear prose that a specific reader can act on.
- [`release-notes`](../release-notes/POWERUP.md) — Write release notes that tell users what changed, why it matters, and what they must do.
- [`editing`](../editing/POWERUP.md) — Edit a draft for clarity, structure, tone, and correctness without erasing the author voice.
