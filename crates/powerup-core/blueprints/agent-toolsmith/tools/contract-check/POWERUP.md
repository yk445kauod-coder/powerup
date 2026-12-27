# contract-check

Checks a proposed tool contract for the decisions that most often get skipped:
inputs, output shape, failure behavior, side effects, and tests.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `tool` | string | yes | Tool name or contract summary. |

## Review rule

A contract that cannot name its failure behavior is not ready for code.
