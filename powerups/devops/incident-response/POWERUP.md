---
name: incident-response
description: Run a calm incident response that restores service first and preserves evidence for learning.
  Use when a production or shared service is degraded or unavailable; users report impact and the cause
  is unknown; a rollback or mitigation needs a clear owner.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: devops
  tags: incident, sre, operations
---
# incident-response

Run a calm incident response that restores service first and preserves evidence for learning.

## When to use

- A production or shared service is degraded or unavailable
- Users report impact and the cause is unknown
- A rollback or mitigation needs a clear owner

## Workflow

1. Declare severity, impact, owner, and next update time; assign communication and investigation roles.
2. Stabilize first: roll back, fail over, disable, or rate-limit with the smallest safe change.
3. Keep a timestamped log of hypotheses, actions, and evidence; do not destroy logs.
4. Close only when impact is measured and follow-ups have owners.

## Quality bar

- There is one incident commander and one communication channel.
- Mitigation is separated from root-cause work.
- Every action is reversible or explicitly approved.

## Output

A live timeline, mitigation record, impact statement, and follow-up list.

## Safety

Do not paste credentials or personal data into the incident channel. Never run untested destructive commands under pressure.

## Use it

```sh
powerup show incident-response
powerup export skill incident-response --output ./skills/incident-response
```

## Related

- [`ci-debugging`](../ci-debugging/POWERUP.md) — Diagnose a failing CI job from logs and environment differences, then produce a reproducible fix.
- [`dockerfile-review`](../dockerfile-review/POWERUP.md) — Review a container image for correctness, size, security, and reproducible builds.
- [`kubernetes-review`](../kubernetes-review/POWERUP.md) — Review Kubernetes manifests for safe rollout, resource limits, probes, security, and operability.
