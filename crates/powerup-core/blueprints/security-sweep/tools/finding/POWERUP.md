# finding

Records one root cause. Symptoms get linked to the root cause instead of creating
duplicate findings.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `title` | string | yes | One-line finding title. |
| `severity` | string | yes | `critical`, `high`, `medium`, or `low`. |

## Rule

A severity without a reachable path is a hypothesis. Include the evidence.
