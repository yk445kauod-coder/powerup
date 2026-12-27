# Release protocol

## Evidence table

| Check | Evidence | Owner |
| --- | --- | --- |
| Tests | exact command and result | engineering |
| Migration | dry-run output and rollback command | data |
| Feature flags | default state and kill switch | engineering |
| Observability | dashboard or query for the new path | operations |
| Support | known issue note and escalation path | support |
| Security | open findings and accepted risks | security |

## Decision rules

- No rollback path means no release.
- A failed required check means no release unless the failure is explicitly
  accepted by the owner named in the release contract.
- A “minor” change that touches auth, billing, or data deletion is not minor.
- The observation window starts when the first real user traffic reaches the
  change, not when the deploy command returns.

## Rollback triggers

Name the trigger in advance:

- error rate above the baseline by a concrete amount;
- new p95 latency above a concrete threshold;
- a user-visible correctness failure;
- a security finding introduced by the release.

A trigger that cannot be measured is a wish, not a trigger.

## Communication

Announce:

1. what is shipping;
2. who is affected;
3. how to detect a problem;
4. how to roll back;
5. when the next update will arrive.
