---
name: editing
description: Edit a draft for clarity, structure, tone, and correctness without erasing the author voice.
  Use when a draft is too long, repetitive, or hard to follow; a document must fit a specific audience
  or publication; you need a final pass before sending.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: writing
  tags: writing, editing, communication
---
# editing

Edit a draft for clarity, structure, tone, and correctness without erasing the author voice.

## When to use

- A draft is too long, repetitive, or hard to follow
- A document must fit a specific audience or publication
- You need a final pass before sending

## Workflow

1. Read once for the promise and structure before changing sentences.
2. Cut filler, merge duplicates, and move the main point earlier.
3. Check facts, names, numbers, links, and terminology.
4. Preserve the author voice; flag uncertain factual changes instead of guessing.

## Quality bar

- The structure matches the reader journey.
- Every paragraph earns its place.
- No meaning was changed without a note.

## Output

An edited draft plus a short change summary and open factual questions.

## Safety

Do not invent facts to make a sentence flow. Do not publish private drafts.

## Use it

```sh
powerup show editing
powerup export skill editing --output ./skills/editing
```

## Related

- [`technical-writing`](../technical-writing/POWERUP.md) — Turn complex technical work into clear prose that a specific reader can act on.
- [`documentation`](../documentation/POWERUP.md) — Build documentation that is easy to find, easy to trust, and easy to keep current.
- [`release-notes`](../release-notes/POWERUP.md) — Write release notes that tell users what changed, why it matters, and what they must do.
