# Tool contract

A tool contract is the smallest set of decisions a caller needs in order to use
the tool safely. Write it before implementation.

## Contract fields

```yaml
name: lookup
purpose: Resolve one identifier to its canonical record.
inputs:
  - name: id
    type: string
    required: true
  - name: format
    type: string
    required: false
    default: json
outputs:
  success: machine-readable record or JSON
  failure: non-zero exit, message names the failed input
side_effects: none
forbidden: network access, arbitrary file reads
timeout_seconds: 10
```

## Questions the contract must answer

- What is the single job?
- What inputs are required, optional, and constrained?
- What does success look like?
- What does each failure look like?
- Is it read-only? Does it write? Where?
- What secret or capability does it need?
- What is the timeout?
- What must never happen?
- How is it tested without production data?

## Review gate

Reject a tool when:

- its name describes a workflow, not a capability;
- an input is an unvalidated blob of flags;
- success depends on an environment variable nobody documented;
- failure is reported only as prose;
- a write has no dry-run or confirmation path;
- the test suite only covers the happy path.

## Output discipline

For an agent caller:

```json
{
  "ok": true,
  "value": {},
  "warnings": [],
  "next": null
}
```

Use `ok: false` with `error.code`, `error.message`, and `error.retryable` for
failures. Keep prose for the human-readable `message`; keep the branchable
fields typed and stable.
