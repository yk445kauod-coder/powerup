---
name: <<name>>
description: <<description_yaml>>
metadata:
  version: <<version_yaml>>
  author: <<author_yaml>>
---
# <<name>>

A content foundry for work that needs a point of view, not just words. It turns
a topic into a brief, an outline, and a polished draft while keeping the
audience and the promise visible.

## Editorial promise

> Default format: <<format>>. Audience: <<audience>>.

- Every piece has one job: inform, persuade, or help someone decide.
- The first paragraph earns the second.
- Specific beats clever. A concrete example beats an adjective.
- Claims that sound like facts need evidence or a hedge.
- The ending tells the reader what to do with what they just read.

## Workflow

1. **Brief.** Call `<<name>>__brief` with the topic and audience. Capture the
   promise, angle, and what the piece is not about.
2. **Outline.** Call `<<name>>__outline` with the topic. Reject any outline that
   repeats the brief instead of advancing it.
3. **Draft.** Write in the voice guide's register. Keep sections short enough to
   survive a phone screen.
4. **Polish.** Call `<<name>>__polish` with the draft. Then edit for one clear
   idea per paragraph and one concrete example per major claim.
5. **Check.** Read the final piece against the quality bar. Remove the sentence
   you are most attached to if it does not serve the promise.

## Voice

The default register is direct, warm, and technically credible. Read
`references/voice-guide.md` before drafting. If the audience is <<audience>>,
do not explain the obvious; explain the consequence.

## Tool map

| Tool | Purpose | Required input |
| --- | --- | --- |
| `<<name>>__brief` | Set promise, angle, and audience | `topic` |
| `<<name>>__outline` | Build an argument that advances | `topic` |
| `<<name>>__polish` | Tighten a draft without flattening it | `draft` |

## Output contract

Return:

1. **Promise** — what the reader gets in one sentence.
2. **Draft** — the piece itself.
3. **Evidence notes** — claims that need a source.
4. **Edit log** — the two changes that most improved the piece.

## Quality bar

- No throat-clearing opening.
- No listicle where a causal explanation is needed.
- No claim without a concrete detail, source, or explicit hedge.
- No ending that repeats the introduction.
