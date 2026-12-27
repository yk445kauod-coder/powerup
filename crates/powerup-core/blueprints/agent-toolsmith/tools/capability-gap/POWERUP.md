# capability-gap

Frames a repeated request as a tool candidate. The output is a starting point
for a contract, not an implementation.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `request` | string | yes | The repeated request. |
| `outcome` | string | no | The desired capability shape. |

## Use

Call it only after the same pattern appears at least twice. A one-off task is
not a tool.
