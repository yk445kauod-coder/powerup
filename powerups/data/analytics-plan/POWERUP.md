---
name: analytics-plan
description: Turn a product question into a measurable analysis plan with definitions, segments, and decision
  rules. Use when a team needs to know whether a feature works; stakeholders disagree about a metric definition;
  an experiment or dashboard needs a clear decision rule.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: data
  tags: analytics, metrics, product
---
# analytics-plan

Turn a product question into a measurable analysis plan with definitions, segments, and decision rules.

## When to use

- A team needs to know whether a feature works
- Stakeholders disagree about a metric definition
- An experiment or dashboard needs a clear decision rule

## Workflow

1. Write the decision the analysis will inform and the smallest metric that answers it.
2. Define numerator, denominator, time window, segments, exclusions, and data source.
3. Choose the comparison, confidence method, and sensitivity to missing data.
4. State in advance what result would change the decision.

## Quality bar

- A reader can reproduce every metric from the definition.
- Segments and exclusions are justified.
- The recommendation is separated from statistical uncertainty.

## Output

An analysis plan with definitions, queries, caveats, and a decision table.

## Safety

Do not expose individual user records. Do not claim causality from an observational chart.

## Use it

```sh
powerup show analytics-plan
powerup export skill analytics-plan --output ./skills/analytics-plan
```

## Related

- [`sql-review`](../sql-review/POWERUP.md) — Review SQL for correctness, performance, transaction safety, and data exposure before it reaches production.
- [`data-quality`](../data-quality/POWERUP.md) — Define and test the freshness, completeness, uniqueness, and validity rules that make a dataset trustworthy.
- [`visualization-review`](../visualization-review/POWERUP.md) — Review a chart or dashboard for truthful encoding, readable hierarchy, and the decision it supports.
