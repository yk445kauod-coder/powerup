---
name: brand-voice
description: Define a brand voice that is recognizable, usable across contexts, and grounded in real examples.
  Use when a product sounds inconsistent across teams or channels; a rebrand needs voice guidance beyond
  adjectives; support and marketing need writing rules they can apply.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: design
  tags: design, brand, content
---
# brand-voice

Define a brand voice that is recognizable, usable across contexts, and grounded in real examples.

## When to use

- A product sounds inconsistent across teams or channels
- A rebrand needs voice guidance beyond adjectives
- Support and marketing need writing rules they can apply

## Workflow

1. Describe the audience, promise, personality, and situations the voice must handle.
2. Choose three voice principles with do/don't examples.
3. Define tone shifts for success, error, urgency, and sensitive moments.
4. Create a small lexicon and a review checklist.

## Quality bar

- Guidance changes an actual sentence, not just a mood board.
- Examples cover normal, error, and high-stakes contexts.
- Rules are short enough to use under deadline.

## Output

A voice guide with principles, examples, tone spectrum, and lexicon.

## Safety

Avoid mocking users or using urgency to pressure them.

## Use it

```sh
powerup show brand-voice
powerup export skill brand-voice --output ./skills/brand-voice
```

## Related

- [`design-critique`](../design-critique/POWERUP.md) — Critique visual and interaction design against the task, hierarchy, and user context rather than personal taste.
- [`ux-flow`](../ux-flow/POWERUP.md) — Map a user journey end to end and remove friction, ambiguity, and unnecessary steps.
- [`content-design`](../content-design/POWERUP.md) — Write interface copy that helps users understand, decide, and recover without ambiguity.
