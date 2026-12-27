# risk-matrix

Ranks the review order. The highest-impact, highest-likelihood surface goes
first, even if it is the smallest part of the diff.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `surface` | string | yes | `auth`, `data`, `api`, `ui`, or `infra`. |
| `likelihood` | string | no | `low`, `medium`, or `high`; defaults to `medium`. |

## Use

Use the output to decide where to spend the first twenty minutes. A large UI
diff can still rank below a three-line auth change.
