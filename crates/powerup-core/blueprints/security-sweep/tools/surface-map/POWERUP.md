# surface-map

Maps the attack surface before any finding is written. It keeps the review from
turning into a list of disconnected observations.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `system` | string | yes | System or change in scope. |

## Output

Scope, entry points, trust boundaries, data stores, and privileged actions.
