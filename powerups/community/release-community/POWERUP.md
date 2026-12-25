---
name: release-community
description: Prepare a community release that credits contributors, explains changes, and channels feedback.
  Use when a project is tagging a public release; contributors and users need a clear upgrade story; feedback
  will arrive in several channels.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: community
  tags: community, release, open-source
---
# release-community

Prepare a community release that credits contributors, explains changes, and channels feedback.

## When to use

- A project is tagging a public release
- Contributors and users need a clear upgrade story
- Feedback will arrive in several channels

## Workflow

1. Collect user-facing changes and contributor credit.
2. Write upgrade notes, known issues, and where to report bugs.
3. Prepare discussion prompts and a support rota.
4. Publish, monitor, and summarize feedback into issues.

## Quality bar

- Contributors are credited accurately.
- Breaking changes and migration steps are explicit.
- Feedback has an owner and a response window.

## Output

A release post, contributor list, support plan, and feedback summary.

## Safety

Do not publish security details before coordinated disclosure.

## Use it

```sh
powerup show release-community
powerup export skill release-community --output ./skills/release-community
```

## Related

- [`contribution-guide`](../contribution-guide/POWERUP.md) — Make it easy for a new contributor to find work, follow standards, and get a review.
- [`issue-triage`](../issue-triage/POWERUP.md) — Turn incoming issues into clear, prioritized, reproducible work without burning out maintainers.
- [`moderation`](../moderation/POWERUP.md) — Set and apply community rules that protect safety, include context, and survive disagreement.
