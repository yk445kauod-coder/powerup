---
name: pricing
description: Design pricing around value, segment willingness to pay, costs, and a testable packaging
  model. Use when a product has no price or an arbitrary one; customers are confused or self-selecting
  badly; you need to test packaging or a price change.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: startup
  tags: startup, pricing, business
---
# pricing

Design pricing around value, segment willingness to pay, costs, and a testable packaging model.

## When to use

- A product has no price or an arbitrary one
- Customers are confused or self-selecting badly
- You need to test packaging or a price change

## Workflow

1. Segment customers by value and usage; define the unit of value.
2. Estimate willingness to pay with interviews, alternatives, and small tests.
3. Model cost-to-serve, margin, expansion, and discount policy.
4. Define a test with guardrails for churn, support, and revenue.

## Quality bar

- Price is tied to a measurable value metric.
- The model includes costs and edge cases.
- The rollout has a rollback and communication plan.

## Output

A pricing proposal with segments, packages, rationale, and test plan.

## Safety

Do not coordinate prices with competitors or make deceptive urgency claims.

## Use it

```sh
powerup show pricing
powerup export skill pricing --output ./skills/pricing
```

## Related

- [`startup-validation`](../startup-validation/POWERUP.md) — Test whether a real customer will change behavior before you build a large product.
- [`fundraising`](../fundraising/POWERUP.md) — Build a fundraising narrative and process around evidence, milestones, and realistic use of funds.
- [`go-to-market`](../go-to-market/POWERUP.md) — Choose a first market, channel, message, and sales motion that fit the product and buyer.
