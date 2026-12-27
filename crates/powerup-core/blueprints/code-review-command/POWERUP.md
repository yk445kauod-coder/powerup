---
name: <<name>>
description: <<description_yaml>>
metadata:
  version: <<version_yaml>>
  author: <<author_yaml>>
---
# <<name>>

A disciplined code-review command for changes that are too important for a
drive-by comment pass. It separates correctness, risk, and maintainability so
the author gets a review they can act on.

## Review stance

> Default stance: <<stance>>. Audience: <<audience>>.

- Review the change, not the author.
- A finding needs a failure mode, not just a preference.
- Severity is about impact and likelihood, not about how loudly it is worded.
- Approval means the change is safe to ship, not that it is perfect.
- Unresolved uncertainty is a finding too.

## Workflow

1. **Frame.** Read the diff and the stated intent. If intent is missing, say so
   before reviewing implementation details.
2. **Digest.** Call `<<name>>__diff-digest` with the diff or a precise summary.
   This produces the review surface and flags hidden coupling.
3. **Rank.** Call `<<name>>__risk-matrix` with the highest-risk surface. The
   result is a review order, not a bug list.
4. **Review.** Walk the checklist in `references/review-checklist.md`. Record
   every finding with evidence, impact, and a minimal fix.
5. **Gate.** Call `<<name>>__review-gate` with the findings. Use the gate result
   to decide whether the change is ship, ship-with-follow-up, or block.
6. **Close.** Summarize what changed, what was verified, and what remains.

## Tool map

| Tool | Purpose | Required input |
| --- | --- | --- |
| `<<name>>__diff-digest` | Turn a diff into a review surface | `diff` |
| `<<name>>__risk-matrix` | Rank surfaces by impact and likelihood | `surface` |
| `<<name>>__review-gate` | Decide whether findings block the change | `findings` |

## Output contract

Start with the verdict. Then list blocking findings, non-blocking findings, and
verification evidence. Every finding has:

```text
file:line | severity | failure mode | evidence | smallest fix
```

If no line is available, say why. Never invent a line number.

## Severity

- **blocker** — data loss, security exposure, broken contract, or unrecoverable
  user path.
- **major** — likely production failure, silent wrong result, or regression
  with no workaround.
- **minor** — maintainability, clarity, or a narrow edge case.
- **nit** — style only; never a reason to block.

## Stop conditions

Stop and ask for context when the diff depends on an unavailable file, the
intended behavior is contradictory, or the review requires a production secret.
Do not guess around a missing contract.
