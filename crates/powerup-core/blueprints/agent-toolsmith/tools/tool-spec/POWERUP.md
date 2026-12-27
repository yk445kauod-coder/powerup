# tool-spec

Drafts the one-line identity of a new tool before its contract is written.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `name` | string | yes | Proposed tool name. |
| `purpose` | string | yes | One sentence describing the single job. |

## Rule

If the purpose contains "and", split the tool.
