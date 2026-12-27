---
name: skill-toolbox
description: An interactive skill that ships its own executable tools.
metadata:
  version: "0.1.0"
  author: "Powerup examples"
---
# skill-toolbox

Use this skill when you need a small, auditable toolbelt instead of one large
prompt. The instructions stay in this file; the code lives in `tools/`.

## Workflow

1. Call `skill-toolbox__lookup` with the term the user asked about.
2. Read the JSON result, including `stdout` and `exitCode`.
3. If the toolbelt does not fit the task, create a new tool with the
   `powerup` MCP action `create-tool`. It becomes available immediately through
   `run-tool` and on the next `tools/list`.
4. Validate the skill after editing with `powerup validate examples/skill-toolbox`.

Tools are ordinary powerups, so they can also be commands, flows, or Wasm
modules. Keep each tool small, give it a clear input schema, and test it before
sharing the skill.
