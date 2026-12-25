# Examples

Every directory here is a complete, validated powerup.

| Example | Kind | What it shows |
| --- | --- | --- |
| `hello-powerup` | executable | One input, one command template, live output |
| `greeting-flow` | flow | A child powerup, captured state, a conditional step and a combined output |
| `sandboxed-hello` | executable | Landlock + seccomp permissions for network, files and commands |
| `code-review` | skill | Agent instructions, `scripts/` and `references/` |
| `writing-review` | skill | Editing workflow with an output contract |
| `design-review` | skill | Interface critique and accessibility checks |
| `video-shotlist` | skill | Production planning with a shot table |
| `wowdgits` | skill | Integrates the wowdgits widget and design-kit library over MCP |

```sh
powerup validate examples/hello-powerup
powerup run examples/hello-powerup --input who=Rust
powerup run examples/greeting-flow --input who=Rust --input signature=Powerup
powerup test examples/greeting-flow
powerup show examples/code-review
powerup show examples/wowdgits
powerup run examples/sandboxed-hello
```

Skill powerups do not run a command. Load them through an MCP prompt or resource, or
copy them into an Agent Skills directory:

```sh
powerup export skill examples/code-review --output ./code-review-skill
```
