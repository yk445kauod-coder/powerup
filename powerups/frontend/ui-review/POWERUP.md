---
name: ui-review
description: Critique an interface against the user job, hierarchy, states, and accessibility instead
  of taste. Use when a screen or component is ready for critique; users miss the primary action or get
  lost in states; you need a prioritized list of visual and interaction fixes.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: frontend
  tags: frontend, design, ux
---
# ui-review

Critique an interface against the user job, hierarchy, states, and accessibility instead of taste.

## When to use

- A screen or component is ready for critique
- Users miss the primary action or get lost in states
- You need a prioritized list of visual and interaction fixes

## Workflow

1. Name the primary user, task, and first screen; inspect the real rendered UI.
2. Check hierarchy, navigation, loading, empty, error, success, disabled, and focus states.
3. Check keyboard, contrast, labels, target sizes, and reduced motion.
4. Report strengths, blocking issues, polish, and a verdict with exact values or alternatives.

## Quality bar

- The next action is findable in under five seconds.
- Every interactive state is covered.
- Accessibility findings cite a concrete failure, not a checklist score.

## Output

A short critique with screenshots or references, blocking fixes, and polish suggestions.

## Safety

Do not invent user research. Do not change production data while testing states.

## Use it

```sh
powerup show ui-review
powerup export skill ui-review --output ./skills/ui-review
```

## Related

- [`accessibility-audit`](../accessibility-audit/POWERUP.md) — Audit a web interface for WCAG-aligned access, keyboard paths, semantics, and assistive-technology behavior.
- [`design-system`](../design-system/POWERUP.md) — Extend or review a design system with tokens, components, states, and adoption guidance.
- [`motion-review`](../motion-review/POWERUP.md) — Make interface motion purposeful, quick, interruptible, and safe for reduced-motion users.
