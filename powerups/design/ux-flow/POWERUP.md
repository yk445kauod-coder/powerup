---
name: ux-flow
description: Map a user journey end to end and remove friction, ambiguity, and unnecessary steps. Use
  when users drop off, hesitate, or need support to finish a task; a new flow spans several screens or
  states; you need to simplify onboarding, checkout, or settings.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: design
  tags: ux, flow, product
---
# ux-flow

Map a user journey end to end and remove friction, ambiguity, and unnecessary steps.

## When to use

- Users drop off, hesitate, or need support to finish a task
- A new flow spans several screens or states
- You need to simplify onboarding, checkout, or settings

## Workflow

1. Name the user goal, entry points, and success state.
2. Map each step, decision, wait, and failure with the information available.
3. Remove steps that do not earn their place; make system status visible.
4. Test the critical path with realistic content and edge cases.

## Quality bar

- Every step has a clear next action and progress signal.
- Errors are recoverable without restarting.
- The shortest safe path is obvious.

## Output

A flow map, friction list, and revised step-by-step experience.

## Safety

Do not add dark patterns or hide costs and consequences.

## Use it

```sh
powerup show ux-flow
powerup export skill ux-flow --output ./skills/ux-flow
```

## Related

- [`design-critique`](../design-critique/POWERUP.md) — Critique visual and interaction design against the task, hierarchy, and user context rather than personal taste.
- [`brand-voice`](../brand-voice/POWERUP.md) — Define a brand voice that is recognizable, usable across contexts, and grounded in real examples.
- [`content-design`](../content-design/POWERUP.md) — Write interface copy that helps users understand, decide, and recover without ambiguity.
