# <<title>>

> Default observation window: <<window>>. Release owner: <<owner>>.

A release conductor suite for teams that want one repeatable path from “ready to
tag” to “shipped with evidence.” It bundles a conductor skill, an internal
changelog tool, a checklist flow, and a standalone release gate.

## Layout

```text
powerups/
  release-conductor/   skill with internal tools
  release-gate/        standalone flow
.mcp.json              Powerup MCP server entry
```

## Quick start

```sh
powerup validate powerups/release-conductor
powerup validate powerups/release-gate
powerup tool list powerups/release-conductor
powerup tool run powerups/release-conductor changelog \
  --input "version=1.4.0" --input "notes=fixed retry storm"
powerup run powerups/release-gate --input version=1.4.0
powerup test powerups/release-gate
```

## Design

The conductor is an instruction skill, not a hidden release robot. It asks the
agent to make release decisions visible: scope, evidence, rollback, and owner.
The gate is a flow so a CI job can call it without loading the skill.

## Handoff

After a release, record what changed, what was verified, and the one thing that
would have caught a near miss earlier. Feed that lesson into the next checklist.
