# Threat model worksheet

## 1. Scope

- System and version:
- Environment: local, staging, production
- In scope:
- Out of scope:
- Authorization and owner:

## 2. Assets

- Credentials and tokens
- Personal data
- Billing or entitlement state
- Source code and build artifacts
- Availability of critical paths

## 3. Entry points

For each entry point record:

```text
entry | protocol | authentication | authorization | rate limit | input validation
```

Include background jobs, webhooks, admin tools, CLIs, and model tool calls.

## 4. Trust boundaries

A boundary is where data or authority changes hands. For each boundary:

- What crosses it?
- Who validates the crossing?
- What happens on validation failure?
- Is the failure observable?

## 5. Abuse cases

Ask how an attacker with each capability would misuse the system:

- unauthenticated internet user
- authenticated low-privilege user
- compromised dependency
- malicious model/tool output
- operator mistake
- stale credential

## 6. Findings

```text
id | title | severity | reachability | evidence | fix | verification
```

One root cause per row. Link symptoms to the root cause instead of duplicating
the row.

## 7. Exit criteria

- No unremediated critical or high finding in scope.
- Every accepted risk has an owner and an expiry.
- Every fix has a regression test or a verification command.
- No secret appears in the report or the test artifacts.
