---
name: startup-validation
description: Test whether a real customer will change behavior before you build a large product. Use when
  you have an idea but no evidence of demand; a team is about to invest in a long build; you need to choose
  between customer segments.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: startup
  tags: startup, validation, product
---
# startup-validation

Test whether a real customer will change behavior before you build a large product.

## When to use

- You have an idea but no evidence of demand
- A team is about to invest in a long build
- You need to choose between customer segments

## Workflow

1. State the riskiest assumption and the customer behavior that would validate it.
2. Interview or observe real target users about current workarounds.
3. Run the smallest test that asks for a costly commitment, not just a compliment.
4. Record evidence, sample bias, and a clear continue/pivot/stop decision.

## Quality bar

- The test measures behavior or commitment, not opinion alone.
- The sample matches the target customer.
- The decision rule is set before seeing results.

## Output

A validation brief with assumptions, evidence, and a decision.

## Safety

Do not mislead participants or collect personal data without consent.

## Use it

```sh
powerup show startup-validation
powerup export skill startup-validation --output ./skills/startup-validation
```

## Related

- [`pricing`](../pricing/POWERUP.md) — Design pricing around value, segment willingness to pay, costs, and a testable packaging model.
- [`fundraising`](../fundraising/POWERUP.md) — Build a fundraising narrative and process around evidence, milestones, and realistic use of funds.
- [`go-to-market`](../go-to-market/POWERUP.md) — Choose a first market, channel, message, and sales motion that fit the product and buyer.
