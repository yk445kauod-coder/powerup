---
name: moderation
description: Set and apply community rules that protect safety, include context, and survive disagreement.
  Use when a community space needs clear norms; a conflict or harmful post needs a response; moderators
  are inconsistent or burned out.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: community
  tags: community, moderation, governance
---
# moderation

Set and apply community rules that protect safety, include context, and survive disagreement.

## When to use

- A community space needs clear norms
- A conflict or harmful post needs a response
- Moderators are inconsistent or burned out

## Workflow

1. Publish short rules with examples and an appeal path.
2. Separate content moderation from personal conflict mediation.
3. Act proportionately, document the reason, and protect reporter privacy.
4. Review patterns and update rules with community input.

## Quality bar

- Rules are specific enough to apply consistently.
- Actions are documented and appealable.
- Moderators have an escalation and wellbeing path.

## Output

A moderation policy, decision record, and escalation workflow.

## Safety

Do not dox, harass, or retaliate. Remove illegal content through the appropriate process.

## Use it

```sh
powerup show moderation
powerup export skill moderation --output ./skills/moderation
```

## Related

- [`contribution-guide`](../contribution-guide/POWERUP.md) — Make it easy for a new contributor to find work, follow standards, and get a review.
- [`issue-triage`](../issue-triage/POWERUP.md) — Turn incoming issues into clear, prioritized, reproducible work without burning out maintainers.
- [`release-community`](../release-community/POWERUP.md) — Prepare a community release that credits contributors, explains changes, and channels feedback.
