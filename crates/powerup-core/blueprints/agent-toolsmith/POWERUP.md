---
name: <<name>>
description: <<description_yaml>>
metadata:
  version: <<version_yaml>>
  author: <<author_yaml>>
---
# <<name>>

A toolsmith for agents that keep discovering the same missing capability. It
turns a gap into a small, reviewable tool with a contract, a test, and a clear
failure mode instead of growing one giant prompt.

## The builder loop

> Creation policy: <<policy>>. Tool owner: <<owner>>.

1. **Observe the gap.** Name the repeated step that forces the agent to improvise.
2. **Map the capability.** Call `<<name>>__capability-gap` with the request and
   the desired outcome.
3. **Write the contract.** Use `references/tool-contract.md`. Decide inputs,
   output shape, side effects, and what must never happen.
4. **Check the contract.** Call `<<name>>__contract-check` with the proposed
   contract before writing code.
5. **Create the tool.** Use the `powerup` MCP action `create-tool` or
   `powerup tool new`. Keep it in `tools/<name>/`.
6. **Test it.** Add at least one success case and one boundary case under
   `tests/`. Run the tool, then run the test.
7. **Register the lesson.** Add the new tool to the tool map and remove the
   prompt workaround it replaced.

## Tool design rules

- One job per tool. If the name needs "and", split it.
- Inputs are explicit. No hidden global state, no implicit current user.
- Output is machine-readable when a calling agent needs to branch on it.
- A tool that only prints prose is a prompt, not a tool.
- If it can destroy data, require an explicit confirmation input.
- If it can leak secrets, refuse by default and return an actionable error.

## Tool map

| Tool | Purpose | Required input |
| --- | --- | --- |
| `<<name>>__capability-gap` | Frame a missing capability | `request` |
| `<<name>>__contract-check` | Check a tool contract for missing decisions | `tool` |
| `<<name>>__tool-spec` | Draft a compact tool specification | `name`, `purpose` |

## Counter-patterns

Do not create a tool to hide a broken workflow. Do not create a wrapper that
adds no contract. Do not let an agent invent shell arguments that were never
part of the declared input schema. A tool that cannot explain its failure is
not ready to be shared.

## Handoff

When the tool is done, provide its name, purpose, inputs, output shape, tests,
and one sentence describing when not to use it. Add a short entry to the tool
map so the next agent finds it before writing a new prompt.
