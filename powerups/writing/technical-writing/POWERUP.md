---
name: technical-writing
description: Turn complex technical work into clear prose that a specific reader can act on. Use when
  a design, migration, or incident needs explanation; readers are confused by jargon or missing context;
  you need documentation that survives handoff.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: writing
  tags: writing, docs, communication
---
# technical-writing

Turn complex technical work into clear prose that a specific reader can act on.

## When to use

- A design, migration, or incident needs explanation
- Readers are confused by jargon or missing context
- You need documentation that survives handoff

## Workflow

1. Name the reader, what they already know, and what they must do after reading.
2. Lead with the decision or outcome; add only the context needed to act.
3. Use concrete examples, short paragraphs, and consistent terms.
4. Cut hedging, repeated background, and claims that lack evidence.

## Quality bar

- The first paragraph answers what this is and why it matters.
- Commands, paths, and version numbers are exact.
- A reader can complete the task without asking a follow-up question.

## Output

A polished document with a clear title, summary, steps, and references.

## Safety

Do not include secrets, customer data, or unsupported claims.

## Use it

```sh
powerup show technical-writing
powerup export skill technical-writing --output ./skills/technical-writing
```

## References

- `references/style-checklist.md` — final clarity pass.

## Related

- [`documentation`](../documentation/POWERUP.md) — Build documentation that is easy to find, easy to trust, and easy to keep current.
- [`release-notes`](../release-notes/POWERUP.md) — Write release notes that tell users what changed, why it matters, and what they must do.
- [`editing`](../editing/POWERUP.md) — Edit a draft for clarity, structure, tone, and correctness without erasing the author voice.
