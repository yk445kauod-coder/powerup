---
name: contribution-guide
description: Make it easy for a new contributor to find work, follow standards, and get a review. Use
  when a repository gets drive-by contributions or none at all; reviewers repeat the same setup and style
  guidance; you need a healthy first-PR experience.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: community
  tags: community, open-source, docs
---
# contribution-guide

Make it easy for a new contributor to find work, follow standards, and get a review.

## When to use

- A repository gets drive-by contributions or none at all
- Reviewers repeat the same setup and style guidance
- You need a healthy first-pr experience

## Workflow

1. Explain setup, test commands, architecture, and where to ask questions.
2. Label good-first issues with scope and acceptance criteria.
3. State review expectations, commit style, and security reporting.
4. Automate what can be checked and keep the human rules short.

## Quality bar

- A newcomer can make a first change without private context.
- Acceptance criteria are testable.
- The guide distinguishes required rules from preferences.

## Output

A contribution guide, issue template, and first-PR checklist.

## Safety

Do not expose maintainer credentials or private roadmap details.

## Use it

```sh
powerup show contribution-guide
powerup export skill contribution-guide --output ./skills/contribution-guide
```

## Related

- [`issue-triage`](../issue-triage/POWERUP.md) — Turn incoming issues into clear, prioritized, reproducible work without burning out maintainers.
- [`moderation`](../moderation/POWERUP.md) — Set and apply community rules that protect safety, include context, and survive disagreement.
- [`release-community`](../release-community/POWERUP.md) — Prepare a community release that credits contributors, explains changes, and channels feedback.
