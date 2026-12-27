# scout

Builds the first search plan for a research question. The plan is deliberately
small: scope, source ladder, falsifier, and stopping rule.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `question` | string | yes | The decision question to investigate. |
| `depth` | string | no | `quick`, `deep`, or `exhaustive`. |

## Use

```sh
powerup tool run <<name>> scout --input "question=Will this API remain supported?"
```

The output is a starting plan, not evidence. Record it in the research handoff.
