# Contributing to Powerup

Thanks for improving Powerup. This project values small, complete changes with
tests and clear error messages.

## Local toolchain

End users install a prebuilt binary and do not need Rust. Contributors need:

- Rust **1.88+** (the toolchain file uses stable)
- `rustfmt` and `clippy`
- A Unix shell or Windows `cmd` for the runner integration tests

## Set up

```sh
git clone https://github.com/yk445kauod-coder/powerup.git
cd powerup
cargo test --workspace
```

Try the checked-in example before changing the runner:

```sh
cargo run -p powerup-cli -- validate examples/hello-powerup
cargo run -p powerup-cli -- run examples/hello-powerup --input who=contributor
```

## Before opening a pull request

Run the same checks as CI:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Keep these invariants:

- No `unsafe`, `unwrap`, `expect`, `panic`, `todo!` or `unimplemented!` in
  library or binary targets. Tests may opt out where a panic is the test failure.
- User input returns an error; it never panics.
- Paths go through `dirs` and `powerup-core::Paths`. Never hard-code `~` or a
  platform separator in code.
- Error messages say what failed, where, and what the user can do next.
- New behavior needs a unit or integration test. Bug fixes need a regression test.
- Do not add placeholders, commented-out code or generated build artifacts.
- Do not commit tokens, credentials, `.env` files or personal data.

## Compatibility

`powerup.yaml` and `POWERUP.md` are public formats. A change to their meaning, the CLI
output used by scripts, or the MCP tool schema is a breaking change and needs a
migration note in the pull request and `CHANGELOG.md`.

## Commit and pull request style

Use a short imperative subject, for example:

```text
fix: reject duplicate input names
feat: expose the MCP tool description
docs: document POWERUP_INPUT_ variables
```

One pull request should solve one problem. Describe the problem, the chosen
solution, the verification commands you ran, and any compatibility or security
impact. Link the issue when one exists.

## Security

Do not report vulnerabilities in a public issue. Follow [SECURITY.md](SECURITY.md).
