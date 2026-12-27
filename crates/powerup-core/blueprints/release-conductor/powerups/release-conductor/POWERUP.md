---
name: release-conductor
description: <<description_yaml>>
metadata:
  version: <<version_yaml>>
  author: <<author_yaml>>
---
# release-conductor

A release conductor for shipping a version with evidence instead of optimism.
It coordinates the human decisions, the machine checks, and the handoff that
makes a release reversible.

## When to use

Use it for a versioned release, a migration, or any change that needs a rollback
plan. Do not use it for a local experiment with no shared state.

## Release contract

> Default observation window: <<window>>. Release owner: <<owner>>.

Before the first command, state:

- version and scope;
- systems and users affected;
- the rollback trigger and owner;
- the evidence required to call the release successful;
- the communication channel and cadence.

If any line is missing, the release is not ready to start.

## Workflow

1. **Freeze scope.** List what is in and what is explicitly out.
2. **Generate the changelog.** Call `release-conductor__changelog` with the
   version and a short notes string.
3. **Run the checklist.** Call `release-conductor__checklist` with the version
   and the release owner. Resolve every unchecked item or record the accepted
   risk.
4. **Gate.** Run the standalone `release-gate` flow with the version and the
   checklist evidence.
5. **Ship.** Announce the version, the rollback path, and the observation window.
6. **Close.** Record outcome, incidents, and the one process change for next time.

## Tool map

| Tool | Purpose | Required input |
| --- | --- | --- |
| `release-conductor__changelog` | Draft the release note | `version`, `notes` |
| `release-conductor__checklist` | Produce the release checklist | `version` |

## Output contract

1. Release identity and scope.
2. Evidence checklist with pass/fail.
3. Changelog.
4. Rollback path and trigger.
5. Observation window and next review time.

Read `references/release-protocol.md` for the decision rules and the evidence
table. The gate is intentionally boring; boring gates survive incidents.
