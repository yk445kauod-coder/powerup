---
name: design-review
description: Review an interface for hierarchy, usability and accessibility. Use when a screen or component needs a design critique.
license: MIT
metadata:
  version: "0.1.0"
  tags: design, accessibility, ux
---
# design-review

Critique an interface against the job the user is trying to finish.

## Workflow

1. Name the primary user, the primary task and the first screen they see.
2. Check the visual hierarchy: can a new user find the next action in under five seconds?
3. Check interaction states: loading, empty, error, success, disabled and focus.
4. Check accessibility: contrast, keyboard path, labels, target size and reduced motion.
5. Check responsive behavior at 360 px and 1440 px before commenting on decoration.
6. Give exact values or concrete alternatives, not vague taste claims.

## Output contract

```text
STRENGTHS
- ...

BLOCKING
- what breaks the task or excludes a user

POLISH
- what would make the interface clearer or more confident

VERDICT
usable | usable-with-fixes | redesign
```
