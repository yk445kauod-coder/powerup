---
name: sql-review
description: Review SQL for correctness, performance, transaction safety, and data exposure before it
  reaches production. Use when a query, migration, or reporting job is changing; a dashboard is slow or
  returns suspicious totals; you need to check joins, NULLs, indexes, and permissions.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: data
  tags: sql, data, database
---
# sql-review

Review SQL for correctness, performance, transaction safety, and data exposure before it reaches production.

## When to use

- A query, migration, or reporting job is changing
- A dashboard is slow or returns suspicious totals
- You need to check joins, nulls, indexes, and permissions

## Workflow

1. Restate the question the query must answer and the expected grain of each row.
2. Check joins, filters, NULL behavior, duplicates, time zones, and aggregation levels.
3. Read the query plan and index usage; test with realistic row counts.
4. Review transaction boundaries, locking, permissions, and sensitive columns.

## Quality bar

- The grain and expected row count are explicit.
- The plan shows why the query is fast enough, not only that it ran.
- No query is used with credentials broader than needed.

## Output

A SQL review with corrected query or migration, plan notes, and verification steps.

## Safety

Do not run production queries without a read-only connection and an explicit limit.

## Use it

```sh
powerup show sql-review
powerup export skill sql-review --output ./skills/sql-review
```

## Related

- [`data-quality`](../data-quality/POWERUP.md) — Define and test the freshness, completeness, uniqueness, and validity rules that make a dataset trustworthy.
- [`analytics-plan`](../analytics-plan/POWERUP.md) — Turn a product question into a measurable analysis plan with definitions, segments, and decision rules.
- [`visualization-review`](../visualization-review/POWERUP.md) — Review a chart or dashboard for truthful encoding, readable hierarchy, and the decision it supports.
