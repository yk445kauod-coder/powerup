---
name: accessibility-audit
description: Audit a web interface for WCAG-aligned access, keyboard paths, semantics, and assistive-technology
  behavior. Use when a release needs an accessibility pass; a component has custom widgets, focus management,
  or motion; you need a prioritized remediation list rather than a raw scanner report.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: frontend
  tags: accessibility, frontend, wcag
---
# accessibility-audit

Audit a web interface for WCAG-aligned access, keyboard paths, semantics, and assistive-technology behavior.

## When to use

- A release needs an accessibility pass
- A component has custom widgets, focus management, or motion
- You need a prioritized remediation list rather than a raw scanner report

## Workflow

1. Identify the user journeys and the controls each one needs.
2. Test keyboard order, visible focus, labels, roles, names, contrast, zoom, and reduced motion.
3. Check forms, dialogs, menus, tables, media, and error announcements with real interactions.
4. Separate blockers from improvements and give the smallest correct fix for each.

## Quality bar

- Every interactive control is reachable and operable by keyboard.
- Status messages and errors are announced, not color-only.
- Findings name the element, the failure, and the expected behavior.

## Output

An accessibility report with severity, evidence, and remediation guidance.

## Safety

Do not claim conformance from automated checks alone. Do not record personal data from test accounts.

## Use it

```sh
powerup show accessibility-audit
powerup export skill accessibility-audit --output ./skills/accessibility-audit
```

## Related

- [`ui-review`](../ui-review/POWERUP.md) — Critique an interface against the user job, hierarchy, states, and accessibility instead of taste.
- [`design-system`](../design-system/POWERUP.md) — Extend or review a design system with tokens, components, states, and adoption guidance.
- [`motion-review`](../motion-review/POWERUP.md) — Make interface motion purposeful, quick, interruptible, and safe for reduced-motion users.
