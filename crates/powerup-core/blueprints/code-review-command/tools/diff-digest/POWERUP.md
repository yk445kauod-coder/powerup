# diff-digest

Produces a stable review surface from a diff or a precise diff summary. It is a
framing tool, not a replacement for reading the change.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `diff` | string | yes | Diff text or changed-file summary. |

## Use

```sh
powerup tool run <<name>> diff-digest --input "diff=src/auth.rs +40 -12"
```

Feed the output into the review checklist. Do not ask the model to infer files
that are not in the diff.
