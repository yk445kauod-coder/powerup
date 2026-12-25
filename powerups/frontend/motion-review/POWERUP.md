---
name: motion-review
description: Make interface motion purposeful, quick, interruptible, and safe for reduced-motion users.
  Use when an interface feels janky, slow, or over-animated; a transition needs to communicate state or
  spatial continuity; motion must respect reduced-motion and performance budgets.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: frontend
  tags: motion, frontend, animation
---
# motion-review

Make interface motion purposeful, quick, interruptible, and safe for reduced-motion users.

## When to use

- An interface feels janky, slow, or over-animated
- A transition needs to communicate state or spatial continuity
- Motion must respect reduced-motion and performance budgets

## Workflow

1. Identify what the motion is supposed to communicate; remove decoration that does not help.
2. Check duration, easing, origin, interruption, and continuity with the user action.
3. Profile composited properties and test on a low-end device or throttled CPU.
4. Provide a reduced-motion path and verify keyboard-triggered flows.

## Quality bar

- Motion does not block input or hide required content.
- No layout-shifting properties are animated when a transform would work.
- Reduced-motion removes non-essential motion without removing feedback.

## Output

A motion inventory with specific fixes, timings, and fallbacks.

## Safety

Do not add autoplaying motion that cannot be paused or reduced.

## Use it

```sh
powerup show motion-review
powerup export skill motion-review --output ./skills/motion-review
```

## Related

- [`ui-review`](../ui-review/POWERUP.md) — Critique an interface against the user job, hierarchy, states, and accessibility instead of taste.
- [`accessibility-audit`](../accessibility-audit/POWERUP.md) — Audit a web interface for WCAG-aligned access, keyboard paths, semantics, and assistive-technology behavior.
- [`design-system`](../design-system/POWERUP.md) — Extend or review a design system with tokens, components, states, and adoption guidance.
