# release-gate

A standalone release gate that a CI job or a human can run without loading the
conductor skill. It checks identity, evidence, and rollback readiness.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `version` | string | yes | Version being released. |
| `checks` | string | no | Evidence checks that must be present. |

## Decision

`ship-only-if-evidence-complete-and-rollback-ready` means exactly that. A missing
check is not a warning; it is a decision for the release owner.
