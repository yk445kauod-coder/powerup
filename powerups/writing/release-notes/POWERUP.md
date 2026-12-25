---
name: release-notes
description: Write release notes that tell users what changed, why it matters, and what they must do.
  Use when a release needs user-facing communication; a changelog is a raw commit list; a breaking change
  or migration needs a clear warning.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: writing
  tags: writing, release, changelog
---
# release-notes

Write release notes that tell users what changed, why it matters, and what they must do.

## When to use

- A release needs user-facing communication
- A changelog is a raw commit list
- A breaking change or migration needs a clear warning

## Workflow

1. Collect changes by user impact, not by commit author or internal ticket.
2. Group features, improvements, fixes, deprecations, and security notes.
3. Call out breaking changes, migration steps, and required versions early.
4. Link evidence, issues, and docs; omit internal noise.

## Quality bar

- A user can decide whether to upgrade from the notes alone.
- Breaking changes have exact migration steps.
- No unverified claims or secrets are included.

## Output

A release note draft with highlights, changes, upgrade notes, and links.

## Safety

Do not disclose vulnerabilities before coordinated disclosure.

## Use it

```sh
powerup show release-notes
powerup export skill release-notes --output ./skills/release-notes
```

## Related

- [`technical-writing`](../technical-writing/POWERUP.md) — Turn complex technical work into clear prose that a specific reader can act on.
- [`documentation`](../documentation/POWERUP.md) — Build documentation that is easy to find, easy to trust, and easy to keep current.
- [`editing`](../editing/POWERUP.md) — Edit a draft for clarity, structure, tone, and correctness without erasing the author voice.
