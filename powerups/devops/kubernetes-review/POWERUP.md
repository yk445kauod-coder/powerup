---
name: kubernetes-review
description: Review Kubernetes manifests for safe rollout, resource limits, probes, security, and operability.
  Use when a deployment, job, or chart is about to ship; pods restart, run out of memory, or receive no
  traffic; you need to review security context, probes, and rollout behavior.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: devops
  tags: kubernetes, devops, reliability
---
# kubernetes-review

Review Kubernetes manifests for safe rollout, resource limits, probes, security, and operability.

## When to use

- A deployment, job, or chart is about to ship
- Pods restart, run out of memory, or receive no traffic
- You need to review security context, probes, and rollout behavior

## Workflow

1. Check workload identity, security context, resources, probes, and termination handling.
2. Verify config and secret delivery, service selectors, ingress, and network policy.
3. Review rollout strategy, disruption budget, autoscaling, and rollback.
4. Add observability for the signals an operator needs during an incident.

## Quality bar

- Pods can start, become ready, and shut down without dropping requests.
- Resource requests and limits are realistic and justified.
- Secrets are referenced, not embedded.

## Output

A manifest review with blocking, recommended, and operational follow-ups.

## Safety

Do not apply changes to a shared cluster without explicit approval.

## Use it

```sh
powerup show kubernetes-review
powerup export skill kubernetes-review --output ./skills/kubernetes-review
```

## Related

- [`ci-debugging`](../ci-debugging/POWERUP.md) — Diagnose a failing CI job from logs and environment differences, then produce a reproducible fix.
- [`dockerfile-review`](../dockerfile-review/POWERUP.md) — Review a container image for correctness, size, security, and reproducible builds.
- [`incident-response`](../incident-response/POWERUP.md) — Run a calm incident response that restores service first and preserves evidence for learning.
