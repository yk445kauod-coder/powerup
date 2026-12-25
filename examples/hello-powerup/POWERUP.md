---
name: hello-powerup
description: Greets a person, agent or thing by name.
metadata:
  version: "0.1.0"
---
# hello-powerup

Greets someone with a friendly one-line message.

## What it does

Prints `Hello, <who>!` to stdout. It is the smallest complete executable powerup:
one declared input, one command template and a documentation file that explains both.

## Inputs

| Input | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `who` | string | no | `world` | The person, agent or thing to greet. |

## Usage

```sh
powerup validate examples/hello-powerup
powerup run examples/hello-powerup
powerup run examples/hello-powerup --input who=Rust
```

## Output

```text
Hello, Rust!
```
