---
name: content-design
description: Write interface copy that helps users understand, decide, and recover without ambiguity.
  Use when a screen has unclear labels, errors, or empty states; a flow needs microcopy for trust and
  progress; marketing language is leaking into product UI.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: design
  tags: design, content, ux-writing
---
# content-design

Write interface copy that helps users understand, decide, and recover without ambiguity.

## When to use

- A screen has unclear labels, errors, or empty states
- A flow needs microcopy for trust and progress
- Marketing language is leaking into product ui

## Workflow

1. Identify the decision or action at each moment.
2. Lead with the user's goal; use plain verbs and specific nouns.
3. Write errors as problem, cause when known, and next step.
4. Test with long names, localization, and screen readers.

## Quality bar

- Labels describe outcomes rather than internal systems.
- Errors tell the user what to do next.
- Copy survives truncation and translation.

## Output

A copy deck by state with rationale and edge-case variants.

## Safety

Do not blame the user or promise outcomes the product cannot deliver.

## Use it

```sh
powerup show content-design
powerup export skill content-design --output ./skills/content-design
```

## Related

- [`design-critique`](../design-critique/POWERUP.md) — Critique visual and interaction design against the task, hierarchy, and user context rather than personal taste.
- [`ux-flow`](../ux-flow/POWERUP.md) — Map a user journey end to end and remove friction, ambiguity, and unnecessary steps.
- [`brand-voice`](../brand-voice/POWERUP.md) — Define a brand voice that is recognizable, usable across contexts, and grounded in real examples.
