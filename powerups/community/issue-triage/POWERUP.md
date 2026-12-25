---
name: issue-triage
description: Turn incoming issues into clear, prioritized, reproducible work without burning out maintainers.
  Use when a tracker has duplicates, vague reports, or stale items; security and regressions are mixed
  with feature requests; contributors need a fair path to review.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: community
  tags: community, triage, maintenance
---
# issue-triage

Turn incoming issues into clear, prioritized, reproducible work without burning out maintainers.

## When to use

- A tracker has duplicates, vague reports, or stale items
- Security and regressions are mixed with feature requests
- Contributors need a fair path to review

## Workflow

1. Classify bug, feature, question, security, and documentation.
2. Ask for reproduction, version, environment, and expected behavior.
3. Label priority by impact and confidence; link duplicates.
4. Set a response and stale policy that is kind and predictable.

## Quality bar

- Each actionable issue has a reproduction or acceptance criteria.
- Security reports move to a private channel.
- Priority reflects user impact, not loudness.

## Output

A triaged queue with labels, owners, and next actions.

## Safety

Do not paste personal data from bug reports into public threads.

## Use it

```sh
powerup show issue-triage
powerup export skill issue-triage --output ./skills/issue-triage
```

## Related

- [`contribution-guide`](../contribution-guide/POWERUP.md) — Make it easy for a new contributor to find work, follow standards, and get a review.
- [`moderation`](../moderation/POWERUP.md) — Set and apply community rules that protect safety, include context, and survive disagreement.
- [`release-community`](../release-community/POWERUP.md) — Prepare a community release that credits contributors, explains changes, and channels feedback.
