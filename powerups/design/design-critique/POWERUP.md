---
name: design-critique
description: Critique visual and interaction design against the task, hierarchy, and user context rather
  than personal taste. Use when a mockup or live screen needs a focused critique; a design feels noisy,
  flat, or hard to scan; you need priorities before a design review.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: design
  tags: design, critique, ux
---
# design-critique

Critique visual and interaction design against the task, hierarchy, and user context rather than personal taste.

## When to use

- A mockup or live screen needs a focused critique
- A design feels noisy, flat, or hard to scan
- You need priorities before a design review

## Workflow

1. State the user, task, and intended first impression before judging visuals.
2. Assess hierarchy, spacing, type, color, contrast, and alignment at real sizes.
3. Check the interaction story: entry, progress, error, empty, and completion.
4. Give a strength, a blocking issue, and a concrete next revision.

## Quality bar

- Feedback is tied to a user consequence or a design principle.
- Exact values or alternatives replace vague taste words.
- The critique distinguishes preference from usability.

## Output

A concise critique with strengths, blocking issues, and one prioritized revision.

## Safety

Do not claim research findings you do not have. Respect brand and accessibility constraints.

## Use it

```sh
powerup show design-critique
powerup export skill design-critique --output ./skills/design-critique
```

## Related

- [`ux-flow`](../ux-flow/POWERUP.md) — Map a user journey end to end and remove friction, ambiguity, and unnecessary steps.
- [`brand-voice`](../brand-voice/POWERUP.md) — Define a brand voice that is recognizable, usable across contexts, and grounded in real examples.
- [`content-design`](../content-design/POWERUP.md) — Write interface copy that helps users understand, decide, and recover without ambiguity.
