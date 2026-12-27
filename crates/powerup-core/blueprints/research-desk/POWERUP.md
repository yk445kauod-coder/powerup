---
name: <<name>>
description: <<description_yaml>>
metadata:
  version: <<version_yaml>>
  author: <<author_yaml>>
---
# <<name>>

A research desk for questions that deserve more than one pass. It turns a
question into a scoped search plan, keeps a source ledger, and produces a
brief with explicit confidence and unresolved contradictions.

Use it when the cost of a wrong answer is higher than the cost of one extra
verification pass. It is tuned for <<audience>> and a <<depth>> investigation.

## When to use this skill

- A decision depends on facts spread across several sources.
- A request mixes facts, inferences, and opinions.
- A previous answer was fast but shallow.
- You need a handoff another person can audit.

Do not use it for a single lookup with an obvious primary source. Use a direct
tool for that and spend the verification effort where it changes a decision.

## Operating contract

1. Never present an inference as a source fact.
2. Every material claim gets a source, a date, and a confidence label.
3. A contradiction is a finding, not a detail to smooth over.
4. Stop when the marginal source would not change the recommendation.
5. Keep the final answer shorter than the evidence that supports it.

## Workflow

1. **Frame.** Restate the decision, the audience, the deadline, and what would
   make the answer wrong. Write these down before searching.
2. **Scout.** Call `<<name>>__scout` with the question and the requested depth.
   Keep its plan; it is the audit trail for the search.
3. **Collect.** Gather primary sources first, then strong secondary sources.
   Record each one with `<<name>>__ledger` as you go, not after writing.
4. **Triangulate.** For each material claim, check whether two independent
   sources agree. If they do not, record the disagreement and lower confidence.
5. **Synthesize.** Call `<<name>>__brief` with the question and the evidence.
   The brief must separate findings, assumptions, and open questions.
6. **Red-team.** Ask what evidence would reverse the recommendation. If that
   evidence is missing, say so in the handoff.

## Tool map

| Tool | Purpose | Required input |
| --- | --- | --- |
| `<<name>>__scout` | Turn the question into a scoped plan | `question` |
| `<<name>>__ledger` | Record one claim and its evidence | `claim`, `source` |
| `<<name>>__brief` | Assemble the decision brief | `question`, `findings` |

Read every tool result as JSON. A non-zero `exitCode` is a signal to stop and
repair the evidence, not a reason to continue with less data.

## Output contract

Return these sections in this order:

1. **Answer** — one paragraph a busy reader can act on.
2. **What we know** — findings with source and confidence.
3. **What we infer** — assumptions clearly labelled as inference.
4. **What we do not know** — gaps that could change the answer.
5. **Recommendation** — the smallest next action that resolves the biggest gap.

## Quality bar

- No uncited number, date, name, or quotation in the final answer.
- No confidence label without a reason.
- No "it is widely known" without a source.
- No recommendation that hides a dependency on an unverified assumption.

The detailed protocol lives in `references/research-protocol.md`. The ledger
schema and confidence rubric live in `references/evidence-ledger.md`.
