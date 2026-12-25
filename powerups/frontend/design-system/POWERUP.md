---
name: design-system
description: Extend or review a design system with tokens, components, states, and adoption guidance.
  Use when teams are duplicating buttons, spacing, color, or form controls; a new component must fit an
  existing system; a design system needs a migration or cleanup plan.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: frontend
  tags: design-system, frontend, tokens
---
# design-system

Extend or review a design system with tokens, components, states, and adoption guidance.

## When to use

- Teams are duplicating buttons, spacing, color, or form controls
- A new component must fit an existing system
- A design system needs a migration or cleanup plan

## Workflow

1. Inventory existing tokens and components, including their real usage.
2. Define the smallest API and state model that covers known use cases.
3. Specify tokens, variants, accessibility behavior, content rules, and examples.
4. Plan migration, deprecation, and ownership so the system survives contact with product work.

## Quality bar

- Tokens have semantic names and a single source of truth.
- Every component documents default, hover, focus, disabled, loading, and error states.
- The proposal says what not to build and why.

## Output

A component or token proposal, usage examples, and a migration plan.

## Safety

Avoid breaking published APIs without a deprecation path and owner.

## Use it

```sh
powerup show design-system
powerup export skill design-system --output ./skills/design-system
```

## Related

- [`ui-review`](../ui-review/POWERUP.md) — Critique an interface against the user job, hierarchy, states, and accessibility instead of taste.
- [`accessibility-audit`](../accessibility-audit/POWERUP.md) — Audit a web interface for WCAG-aligned access, keyboard paths, semantics, and assistive-technology behavior.
- [`motion-review`](../motion-review/POWERUP.md) — Make interface motion purposeful, quick, interruptible, and safe for reduced-motion users.
