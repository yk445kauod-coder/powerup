# gate

Applies the release exit criteria. Reachable critical or high findings block
release until fixed or explicitly accepted by the system owner.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `findings` | string | yes | Findings with severity labels. |

## Accepted risk

An accepted risk must name an owner, a reason, and an expiry. "We will fix it
later" is not an accepted risk.
