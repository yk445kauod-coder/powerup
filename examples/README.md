# Examples

Every directory here is a complete, validated powerup.

| Example | Kind | What it shows |
| --- | --- | --- |
| `hello-powerup` | executable | One input, one command template, live output |
| `capability-demo` | capability | Tool execution, agent handoff, resume and evidence in an isolated worktree |
| `greeting-flow` | flow | A child powerup, captured state, a conditional step and a combined output |
| `parallel-flow` | flow | Independent steps with `needs`, concurrent execution and a join step |
| `skill-toolbox` | skill | Internal command and flow tools exposed over MCP and through `powerup tool` |
| `sandboxed-hello` | executable | Landlock + seccomp permissions for network, files and commands |
| `code-review` | skill | Agent instructions, `scripts/` and `references/` |
| `writing-review` | skill | Editing workflow with an output contract |
| `design-review` | skill | Interface critique and accessibility checks |
| `video-shotlist` | skill | Production planning with a shot table |
| `wowdgits` | skill | Integrates the wowdgits widget and design-kit library over MCP |

```sh
powerup validate examples/hello-powerup
powerup capability validate examples/capability-demo
powerup capability run examples/capability-demo --input task=proof
powerup run examples/hello-powerup --input who=Rust
powerup run examples/greeting-flow --input who=Rust --input signature=Powerup
powerup test examples/greeting-flow
powerup run examples/parallel-flow
powerup test examples/parallel-flow
powerup tool list examples/skill-toolbox
powerup tool run examples/skill-toolbox lookup --input query=rust
powerup tool run examples/skill-toolbox repo-check
powerup test examples/skill-toolbox/tools/lookup
powerup show examples/code-review
powerup show examples/wowdgits
powerup run examples/sandboxed-hello
```

Skill powerups do not run a command. Load them through an MCP prompt or resource, or
copy them into an Agent Skills directory:

```sh
powerup export skill examples/code-review --output ./code-review-skill
```

## Generate a deep example

Blueprints are built into the `powerup` binary. They render a complete skill or
suite, validate every manifest, and leave a runnable project behind:

```sh
powerup blueprint list
powerup blueprint create research-desk research-desk-example --set depth=exhaustive
powerup validate research-desk-example
powerup tool run research-desk-example scout --input "question=Should we migrate?"
powerup blueprint create release-conductor release-suite
powerup run release-suite/powerups/release-gate --input version=1.4.0
```

The generated trees include their own tests, so `powerup test` works immediately.
