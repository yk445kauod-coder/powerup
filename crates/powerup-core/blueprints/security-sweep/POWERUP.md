---
name: <<name>>
description: <<description_yaml>>
metadata:
  version: <<version_yaml>>
  author: <<author_yaml>>
---
# <<name>>

A security sweep for a concrete system, change, or release. It maps the attack
surface, turns observations into findings with evidence, and gates the result
on clear exit criteria.

## Ground rules

> Default scope: <<scope>>. Risk owner: <<owner>>.

- Scope first. A finding outside the agreed boundary is a note, not a blocker.
- Evidence beats adjectives. Name the path, request, file, or configuration.
- Do not test against production without written authorization.
- Never paste live secrets into a report. Reference their location and rotate.
- A theoretical issue with no reachable path is a hardening note, not a breach.

## Workflow

1. **Map.** Call `<<name>>__surface-map` with the system in scope. List entry
   points, trust boundaries, data stores, and privileged operations.
2. **Inspect.** Read the threat model in `references/threat-model.md`. For each
   boundary, ask what crosses it and what validates the crossing.
3. **Record.** Call `<<name>>__finding` for every observation. Use one finding
   per root cause, not one per symptom.
4. **Verify.** Reproduce the highest-severity finding in a safe environment.
   Keep the reproduction steps and the negative control.
5. **Gate.** Call `<<name>>__gate` with the findings. Any reachable critical or
   high finding blocks release until fixed or explicitly accepted.
6. **Handoff.** Give the owner finding IDs, severity, evidence, fix, and
   verification step.

## Tool map

| Tool | Purpose | Required input |
| --- | --- | --- |
| `<<name>>__surface-map` | Map entry points and trust boundaries | `system` |
| `<<name>>__finding` | Record one root cause with severity | `title`, `severity` |
| `<<name>>__gate` | Apply release exit criteria | `findings` |

## Severity

- **critical** — remote code execution, auth bypass, mass data exposure.
- **high** — privilege escalation, secret exposure, destructive action.
- **medium** — limited data exposure, denial of service, weak isolation.
- **low** — hardening, defense in depth, low-reachability issue.

## Output contract

1. Scope and assumptions.
2. Attack surface map.
3. Findings ordered by severity, with evidence.
4. Release decision and accepted risks.
5. Next verification step.

## Stop conditions

Stop when authorization is unclear, when a test would expose real user data, or
when containment requires an action outside the agreed scope. Escalate instead
of improvising.
