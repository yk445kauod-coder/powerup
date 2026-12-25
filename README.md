<p align="center">
  <img src="assets/logo.jpg" width="420" alt="Tricks logo: a black four-point sparkle inside an orange circle on a white rounded square">
</p>

<h1 align="center">Tricks</h1>

<p align="center">
  <a href="https://github.com/yk445kauod-coder/tricks/actions/workflows/ci.yml"><img src="https://github.com/yk445kauod-coder/tricks/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <a href="https://github.com/yk445kauod-coder/tricks/releases/latest"><img src="https://img.shields.io/github/v/release/yk445kauod-coder/tricks?color=F46623&label=release" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-F46623.svg" alt="License: MIT"></a>
  <a href="https://github.com/yk445kauod-coder/tricks/releases/latest"><img src="https://img.shields.io/badge/platforms-Linux%20%7C%20macOS%20%7C%20Windows-F46623.svg" alt="Prebuilt binaries for Linux, macOS and Windows"></a>
  <a href="https://modelcontextprotocol.io"><img src="https://img.shields.io/badge/MCP-stdio-F46623.svg" alt="MCP over stdio"></a>
</p>

<p align="center"><strong>Small, self-contained units that people and AI agents can inspect, validate and run.</strong></p>

Tricks is a Rust workspace and a command line tool for creating reusable **tricks**.
A trick is two files: `TRICK.md` explains it in plain language, and `trick.yaml`
describes it in a way machines can validate and execute. One format, two audiences,
no build step and no server required.

```sh
trick run examples/hello-trick --input who=Rust
# Hello, Rust!
```

## Why Tricks?

- **Small** — a trick is one command plus declared inputs. There is no plugin runtime.
- **Honest** — `trick validate` checks the manifest, the documentation and every
  placeholder before anything runs.
- **For agents** — the `trick` MCP tool exposes `list`, `show` and `run` over stdio,
  so an agent can discover a trick, read its docs and run it with validated inputs.
- **For people** — the CLI is friendly, streams output live and returns the exit code
  you expect.
- **Rust native** — annotate a function with `#[trick]` and it appears in the Rust
  registry with its name, docs and parameters derived automatically.

## Install

No Rust toolchain is needed. Tricks ships a prebuilt binary for Linux x86_64,
macOS (Intel and Apple silicon), and Windows x86_64.

Linux and macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/yk445kauod-coder/tricks/main/scripts/install.sh | sh
```

Windows PowerShell:

```powershell
irm https://raw.githubusercontent.com/yk445kauod-coder/tricks/main/scripts/install.ps1 | iex
```

The installer downloads the matching archive, verifies its SHA-256 checksum and
installs `trick` for the current user. It needs `curl` or `wget` on Linux/macOS;
Windows uses the built-in PowerShell downloader.

Pin a release or choose another directory:

```sh
TRICK_VERSION=v0.1.1 TRICK_INSTALL_DIR="$HOME/bin" sh scripts/install.sh
```

You can also download an archive from the
[releases page](https://github.com/yk445kauod-coder/tricks/releases) and put the
single `trick` binary anywhere on your `PATH`. The Linux build is statically
linked; the macOS and Windows builds use only the operating system runtime.

### Build from source

Contributors need Rust **1.88+** (edition 2024):

```sh
cargo install --path crates/trick-cli
```

Or build a local binary without installing:

```sh
cargo build --release
./target/release/trick --help
```

## Quick start

```sh
# 1. create a trick in ./hello-trick
trick new hello-trick

# 2. validate it
cd hello-trick
trick validate .

# 3. run it
trick run .

# 4. make it available from every project
trick install .
trick run hello-trick
```

Try the checked-in example from the repository root:

```sh
trick validate examples/hello-trick
trick run examples/hello-trick
trick run examples/hello-trick --input who=agent
```

## How a trick works

```text
hello-trick/
├── TRICK.md     # human + agent documentation, H1 = trick name
└── trick.yaml   # machine-readable manifest
```

`trick list` reads `./tricks` in the current project and `~/.trick/tricks` for
installed tricks. `trick new` creates `./<name>`; a freshly created trick can be run
by name too.

Trick resolution order for `show` and `run`:

1. a path, when the argument looks like a path (`./demo`, `/tmp/demo`, `..\demo`)
2. `./tricks/<name>` (the project copy wins)
3. `~/.trick/tricks/<name>` (the installed copy)
4. `./<name>` (the folder `trick new` just created)

## Trick format

### `trick.yaml`

```yaml
name: hello-trick
version: 0.1.0
description: Says hello to someone
author: ""
tags:
  - example
  - greeting
inputs:
  - name: who
    type: string
    required: false
    default: world
    description: The person, agent or thing to greet
run:
  command: "echo Hello, {{who}}!"
```

| Field | Required | Rules |
| --- | --- | --- |
| `name` | yes | lowercase letters, digits and single hyphens; max 64 chars |
| `version` | yes | semantic version, for example `0.1.0` |
| `description` | yes | one clear sentence |
| `author` | no | free text; may be empty |
| `tags` | no | unique, no whitespace, max 32 chars each |
| `inputs` | no | list of input declarations |
| `run.command` | yes | command template, non-empty |

Unknown fields are rejected so a typo is an error instead of a silent surprise.

### Inputs

| Field | Required | Rules |
| --- | --- | --- |
| `name` | yes | letter or `_`, then letters, digits, `_` or `-` |
| `type` | no | `string` (default), `integer`, `number` or `boolean` |
| `required` | no | defaults to `false`; required inputs cannot have a default |
| `default` | no | must match `type` and be a member of `choices` when choices exist |
| `choices` | no | allowed values; useful for constrained inputs |
| `description` | no | shown by `trick show` and the MCP `show` action |

Optional inputs without a default are passed as an empty string.

### Command templates

Use `{{name}}` or `{{ name }}` inside `run.command`. Placeholders must refer to a
declared input; `trick validate` reports unknown or unterminated placeholders.

Commands are executed **directly**, without a shell:

- arguments are split with shell-like quoting (`'`, `"`, `\`),
- values are substituted after tokenization, so `--input who="big world"` stays
  one argument even though it contains a space,
- pipes, redirects and globs need an explicit shell, for example
  `sh -c "echo {{who}} | tr a-z A-Z"` (Unix) or `cmd /C echo {{who}}` (Windows).

On Windows, if an executable is not found, Tricks retries through `cmd /C` so
built-ins such as `echo` still work.

The trick process receives:

| Variable | Value |
| --- | --- |
| `TRICK_NAME` | manifest name |
| `TRICK_VERSION` | manifest version |
| `TRICK_DIR` | trick directory |
| `TRICK_MANIFEST` | path to `trick.yaml` |
| `TRICK_INPUT_<NAME>` | each resolved input, uppercased with `-` → `_` |

`trick run` streams stdout and stderr directly and exits with the command's exit code.
A command killed by a signal is reported and exits with code 1.

### `TRICK.md`

`TRICK.md` is required. Start it with an H1 equal to the trick name, then explain
what the trick does, its inputs and an example. `trick show` prints the file
verbatim; MCP `show` returns it in the JSON payload.

A mismatched or missing H1 is a **warning** so existing tricks keep working;
missing files and invalid YAML are **errors**.

### Validation

`trick validate [path]` (default `.`) checks:

- `trick.yaml` exists, is valid YAML and has no unknown fields,
- name, version, description and tags follow the rules,
- input names are unique and defaults/choices match their types,
- required inputs do not declare defaults,
- `run.command` is non-empty, tokenizes correctly and uses only declared inputs,
- `TRICK.md` exists and has a matching H1 heading.

Errors exit with code 1. Warnings are printed but exit with code 0.

## CLI reference

Global options: `-v`/`--verbose` (repeat for debug and trace), `--no-color`.
The `NO_COLOR` environment variable also disables ANSI colors.

| Command | What it does |
| --- | --- |
| `trick new <name>` | create `./<name>/TRICK.md` and `./<name>/trick.yaml` |
| `trick list` | list local and installed tricks with health warnings |
| `trick show <name>` | show metadata, inputs, command and `TRICK.md` |
| `trick validate [path]` | validate a trick directory or `trick.yaml` |
| `trick run <name> [--input key=value]` | run a trick and propagate its exit code |
| `trick install <path> [--force]` | copy a validated trick into `~/.trick/tricks` |
| `trick doctor` | check environment, folders and settings |
| `trick mcp` | run the MCP server over stdio |

### `trick new`

Creates a complete, valid trick with a greeting command, a README-style
`TRICK.md` and no placeholders or TODOs. Refuses to overwrite an existing folder.

### `trick list`

Prints `NAME`, `VERSION`, `SOURCE` (`local` or `installed`) and `DESCRIPTION`.
Invalid tricks are reported as warnings on stderr and do not hide valid ones.

### `trick show`

Accepts a name or a path. Shows the source, author, tags, inputs (with defaults and
choices), the command and the full documentation.

### `trick validate`

```sh
trick validate
trick validate examples/hello-trick
trick validate examples/hello-trick/trick.yaml
```

### `trick run`

```sh
trick run hello-trick
trick run hello-trick --input who=Rust
trick run hello-trick -i who=Rust -i loud=true
```

`--input` is repeatable. Values may contain `=`; a duplicate key is an error.
Unknown or missing inputs produce a clear error before the command starts.

### `trick install`

Validates the source, copies it to `~/.trick/tricks/<name>`, and refuses to replace
an existing install unless `--force` is passed. The copy is staged and renamed, so a
failed install does not leave a half-written trick behind.

### `trick doctor`

Checks the OS, architecture, home directory, current directory, `PATH`, shell,
storage base, install folder, local folder, catalog health, duplicate/shadowed names,
`TRICKS_HOME`, `NO_COLOR`, `RUST_LOG` and the MCP transport. Failures exit with 1;
warnings do not.

## MCP server

`trick mcp` speaks **JSON-RPC 2.0 over stdio**, one JSON message per line. It exposes
one tool named `trick` with three actions:

| Action | Arguments | Result |
| --- | --- | --- |
| `list` | none | `tricks` array and `problems` array |
| `show` | `name` | manifest fields, inputs, command, docs, paths and scope |
| `run` | `name`, optional `inputs` | command, stdout, stderr, exit code and success |

Example MCP client configuration:

```json
{
  "mcpServers": {
    "tricks": {
      "command": "trick",
      "args": ["mcp"]
    }
  }
}
```

Example request:

```json
{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"trick","arguments":{"action":"run","name":"hello-trick","inputs":{"who":"Rust"}}}}
```

The result is a normal MCP tool result whose text is pretty-printed JSON. Execution
failures (missing trick, invalid input, non-zero exit) set `isError: true` and keep
the structured details in the text payload.

stdout carries protocol messages only; logs go to stderr. Use `-v` or `RUST_LOG` for
diagnostics.

## Rust macro

Add the core and macro crates to your project:

```toml
[dependencies]
trick-core = { path = "../tricks/crates/trick-core" }
trick-macros = { path = "../tricks/crates/trick-macros" }
serde_json = "1"
```

```rust
use trick_macros::trick;

/// Adds two numbers.
#[trick]
fn add(a: i64, b: i64) -> i64 {
    a + b
}

/// Greets someone.
#[trick]
async fn greet(name: String) -> Result<String, String> {
    if name.is_empty() {
        return Err("name is empty".to_owned());
    }
    Ok(format!("Hello {name}"))
}
```

The function name becomes the trick name in kebab-case (`search_docs` →
`search-docs`), and the doc comment becomes the description. The function is kept,
so you can still call it normally.

```rust
use serde_json::json;
use trick_core::registry;

let args = json!({ "a": 2, "b": 3 });
let args = args.as_object().cloned().unwrap_or_default();
let value = registry::call("add", args).await?;
assert_eq!(value, json!(5));
```

- Parameters must be owned types implementing `DeserializeOwned`.
- Return values must implement `Serialize`; `Result<T, E>` is supported when
  `E: Display`.
- Sync and async functions are supported.
- Override metadata with `#[trick(name = "my-trick", description = "...")]`.
- The macro rejects generic functions, `self` receivers, patterns, references and
  `impl Trait` parameters with a clear compile error.

See `crates/trick-macros/tests/registry.rs` for a working example of every supported
return and argument shape.

## Project layout

```text
tricks/
├── Cargo.toml
├── crates/
│   ├── trick-core/      # parse, validate, store, template, execute, registry
│   ├── trick-cli/       # the `trick` binary
│   ├── trick-macros/    # the #[trick] attribute macro
│   └── trick-mcp/       # stdio MCP server with the `trick` tool
├── examples/
│   └── hello-trick/
│       ├── TRICK.md
│       └── trick.yaml
├── assets/
│   ├── logo.svg
│   └── logo.jpg
├── scripts/
│   ├── install.sh       # Linux/macOS binary installer
│   └── install.ps1      # Windows binary installer
└── README.md
```

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

The workspace has no `unsafe` code and denies `unwrap`, `expect`, `panic`, `todo`,
`unimplemented` and `dbg!` in library and binary targets. Tests opt out of the
`unwrap`/`expect` lints where a panic is the correct test failure.

## Identity

The Tricks mark is a black four-point sparkle centered inside an irregular orange
circle on a white rounded square, presented on a soft lavender field. The accent is
**`#F46623`**, used for the logo, terminal headings and the `✦` that starts friendly
output. The voice is playful but technical: say what the trick does, then show the
command.

## Contributing

Issues and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md)
before changing the format, the CLI contract or the MCP schema. Security reports
belong in [SECURITY.md](SECURITY.md), not in a public issue.

## License

MIT — see [LICENSE](LICENSE).
