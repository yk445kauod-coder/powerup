# ledger

Records one evidence row. Keep the claim atomic: if a sentence contains two
facts that can fail independently, split it into two rows.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `claim` | string | yes | One falsifiable claim. |
| `source` | string | yes | URL, path, or record identifier. |
| `confidence` | string | no | `low`, `medium`, or `high`. |

## Rule

A source you cannot reopen is not evidence. Save a local copy or a stable
identifier before recording the row.
