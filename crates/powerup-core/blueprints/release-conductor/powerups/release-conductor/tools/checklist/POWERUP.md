# checklist

Produces the evidence checklist for a release. It does not tick the boxes; it
tells the conductor what must be ticked.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `version` | string | yes | Version being released. |
| `owner` | string | no | Accountable owner. |

## Rule

Every unchecked item gets a fix, an accepted risk with an owner, or a decision
not to ship.
