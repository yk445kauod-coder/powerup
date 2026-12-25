# hello-trick

A tiny, complete trick that greets someone. It is the example used in the README,
and a good template for your first trick.

## What it does

Runs `echo Hello, {{who}}!` and prints the result. The `who` input defaults to
`world`, so the trick works with no arguments at all.

## Inputs

| Name | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `who` | string | no | `world` | The person, agent or thing to greet |

## Usage

```sh
# from the repository root
trick validate examples/hello-trick
trick run examples/hello-trick
trick run examples/hello-trick --input who=Rust
```

Output:

```text
Hello, Rust!
```

Once installed, the trick can be called by name from any directory:

```sh
trick install examples/hello-trick
trick run hello-trick --input who=agent
```

## How it works

1. `trick validate` checks the manifest, the declared inputs and the placeholders
   used by the command.
2. `trick run` resolves the inputs, substitutes `{{who}}` into the command, and
   executes it directly.
3. Output is streamed to your terminal and the command's exit code becomes the
   exit code of `trick run`.

## Make it yours

Change `run.command` to do something useful, update this file so people and agents
know what changed, then run `trick validate .` again. Keep the H1 heading equal to
the trick name.
