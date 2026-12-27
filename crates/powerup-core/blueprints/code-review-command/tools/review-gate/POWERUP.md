# review-gate

Turns findings into a merge decision. Any blocker blocks. Majors may ship only
with an explicit owner and follow-up. Minors and nits never block.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `findings` | string | yes | Findings with severity labels. |

## Rule

The gate is a decision aid. A human reviewer still owns the final judgement,
especially when the failure mode is not fully understood.
