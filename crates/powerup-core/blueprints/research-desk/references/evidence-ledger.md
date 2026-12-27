# Evidence ledger and confidence rubric

## Record shape

```yaml
claim: "The API stopped accepting legacy tokens on 2025-03-01."
source: "https://example.com/changelog"
source_date: "2025-02-20"
source_type: primary
direction: supports
confidence: high
note: "Release note names the cutoff and the replacement flow."
```

## Confidence rubric

| Label | Use when |
| --- | --- |
| high | Primary source directly states it; date is current; no credible contradiction. |
| medium | Strong secondary source, or primary source with an important gap in scope. |
| low | Single weak source, stale evidence, inference, or unresolved contradiction. |

Confidence is about the claim, not about how confident the writer feels.

## Direction

- `supports`: the source gives evidence for the claim.
- `contradicts`: the source gives evidence against the claim.
- `context`: the source defines terms, history, or constraints but does not settle the claim.

A contradiction with a strong source is more valuable than three weak
confirmations. Surface it early.

## Completeness check

Before the brief is written:

- every material claim has a ledger row;
- every high-confidence claim has a primary source;
- every contradiction has an owner or a next action;
- every open question says what would close it;
- every number has a unit and a date.

## Anti-patterns

- **Source laundering:** citing an article that cites the primary source.
- **False precision:** quoting a number without its measurement conditions.
- **Recency blindness:** assuming the newest source is the most correct.
- **Consensus by repetition:** treating several copies of one press release as
  independent confirmation.
- **Confidence inflation:** calling a coherent story "high confidence" without
  independent evidence.
