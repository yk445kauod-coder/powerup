---
name: visualization-review
description: Review a chart or dashboard for truthful encoding, readable hierarchy, and the decision it
  supports. Use when a dashboard is crowded, misleading, or rarely used; a chart type or scale may distort
  the data; you need a clearer view for a specific audience and decision.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: data
  tags: data-viz, design, analytics
---
# visualization-review

Review a chart or dashboard for truthful encoding, readable hierarchy, and the decision it supports.

## When to use

- A dashboard is crowded, misleading, or rarely used
- A chart type or scale may distort the data
- You need a clearer view for a specific audience and decision

## Workflow

1. Name the audience, decision, and one message the view must make obvious.
2. Check scale, baseline, units, aggregation, color, labels, and chart type.
3. Remove decoration and ensure color is not the only encoding.
4. Test empty, loading, error, and small-screen states.

## Quality bar

- The chart answers one question without a caption decoder ring.
- Axes and units are honest and visible.
- Color and labels remain usable for color-vision deficiency.

## Output

A prioritized visualization critique with a concrete revised structure.

## Safety

Do not hide uncertainty or truncate axes to manufacture a story.

## Use it

```sh
powerup show visualization-review
powerup export skill visualization-review --output ./skills/visualization-review
```

## Related

- [`sql-review`](../sql-review/POWERUP.md) — Review SQL for correctness, performance, transaction safety, and data exposure before it reaches production.
- [`data-quality`](../data-quality/POWERUP.md) — Define and test the freshness, completeness, uniqueness, and validity rules that make a dataset trustworthy.
- [`analytics-plan`](../analytics-plan/POWERUP.md) — Turn a product question into a measurable analysis plan with definitions, segments, and decision rules.
