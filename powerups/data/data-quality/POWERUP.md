---
name: data-quality
description: Define and test the freshness, completeness, uniqueness, and validity rules that make a dataset
  trustworthy. Use when a dashboard or model depends on untrusted data; a pipeline silently changes volume
  or schema; you need data contracts and alerting that catch bad data early.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: data
  tags: data-quality, analytics, testing
---
# data-quality

Define and test the freshness, completeness, uniqueness, and validity rules that make a dataset trustworthy.

## When to use

- A dashboard or model depends on untrusted data
- A pipeline silently changes volume or schema
- You need data contracts and alerting that catch bad data early

## Workflow

1. Identify the dataset grain, owner, consumers, and decisions it supports.
2. Specify freshness, completeness, uniqueness, validity, and referential checks with thresholds.
3. Test the rules against current data and historical edge cases.
4. Wire failures to alerts, quarantine, or safe fallback and document ownership.

## Quality bar

- Every critical column has an observable quality rule.
- Thresholds and alert routing are explicit.
- Bad data cannot silently overwrite good data.

## Output

A data contract with quality rules, queries, thresholds, and response steps.

## Safety

Do not copy production data into a report. Aggregate or mask sensitive values.

## Use it

```sh
powerup show data-quality
powerup export skill data-quality --output ./skills/data-quality
```

## Related

- [`sql-review`](../sql-review/POWERUP.md) — Review SQL for correctness, performance, transaction safety, and data exposure before it reaches production.
- [`analytics-plan`](../analytics-plan/POWERUP.md) — Turn a product question into a measurable analysis plan with definitions, segments, and decision rules.
- [`visualization-review`](../visualization-review/POWERUP.md) — Review a chart or dashboard for truthful encoding, readable hierarchy, and the decision it supports.
