# brief

Assembles the final decision brief. It keeps the question and the evidence in
separate steps so a reader can audit the chain.

## Inputs

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `question` | string | yes | The decision question. |
| `findings` | string | yes | Condensed evidence with confidence labels. |

## Output contract

The downstream answer should contain answer, known, inferred, unknown, and next
action. If a section is empty, say why instead of omitting it.
