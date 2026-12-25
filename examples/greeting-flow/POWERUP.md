---
name: greeting-flow
description: Compose a greeting from a child powerup and add an optional signature.
---

# greeting-flow

A small flow that shows the three pieces of composition:

1. a child powerup (`hello`) receives a rendered input;
2. a condition skips the signature step when `signature` is empty;
3. `flow.output` combines the captured stdout of the steps.

## Inputs

- `who` — the person to greet, default `world`.
- `signature` — optional line appended below the greeting.

## Usage

```sh
powerup run greeting-flow
powerup run greeting-flow --input who=Rust --input signature=Powerup
powerup test greeting-flow
```

## How it works

The `greet` step runs the sibling `hello` powerup and captures its stdout as
`steps.greet.stdout`. The `sign` step only runs when `signature` is not empty.
The final output concatenates both captured values; a skipped step contributes
an empty string.

## Tests

`tests/default.yaml` and `tests/signed.yaml` cover the default and signed cases.
