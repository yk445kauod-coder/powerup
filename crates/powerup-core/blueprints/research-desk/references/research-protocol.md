# Research protocol

This protocol is intentionally explicit. It is the difference between a search
and a research pass.

## Phase 0 — decision frame

Write four lines before collecting anything:

- Decision: what changes if the answer is different?
- Audience: <<audience>>
- Depth: <<depth>>
- Falsifier: what evidence would make the recommendation wrong?

If the falsifier cannot be named, the question is not ready. Narrow it.

## Phase 1 — source ladder

Prefer sources in this order:

1. Primary records: filings, specifications, source code, datasets, official logs.
2. First-party explanations: vendor documentation, release notes, maintainers.
3. Independent analysis: reproducible benchmarks, peer-reviewed work.
4. Reporting and commentary: useful for leads, never sufficient alone.

For every source record: title, publisher, date, URL or local path, source type,
and what exactly it supports. A source that supports nothing is noise.

## Phase 2 — evidence ledger

One row per claim, not one row per source. A source can support several claims;
a claim can require several sources. The ledger format is:

```text
claim | source | source_date | confidence | direction | note
```

`direction` is `supports`, `contradicts`, or `context`. `confidence` is
`high`, `medium`, or `low`. Use the rubric in `evidence-ledger.md`.

## Phase 3 — triangulation

A claim is eligible for the answer when:

- it has at least one primary source, or two independent strong sources;
- its date is appropriate for the question;
- no stronger source contradicts it;
- the wording does not outrun the evidence.

If one of these fails, move the claim to open questions or lower confidence.
Do not average away a contradiction.

## Phase 4 — synthesis

The brief has five sections: answer, known, inferred, unknown, next action.
Keep facts and inferences in separate sections even when they point the same
way. A reader should be able to remove every inference and still understand
what is known.

## Phase 5 — adversarial pass

Ask three questions:

1. What would a skeptical practitioner challenge first?
2. Which claim is load-bearing for the recommendation?
3. What is the cheapest test that could break it?

If the cheapest test is available, run it before recommending anything
expensive. If it is not available, name it as the next action.

## Phase 6 — handoff

The handoff is complete when another researcher can reconstruct the search
without asking you what you meant. That means the question, the plan, the
ledger, the contradictions, and the stopping reason are all visible.
