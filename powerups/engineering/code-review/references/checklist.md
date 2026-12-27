# Review checklist

- Behavior: does the change do what it claims?
- Boundaries: empty, huge, malformed, concurrent, and denied input.
- Errors: are failures explicit, recoverable, and logged safely?
- Compatibility: API, schema, config, migration, and rollback.
- Security: authorization, injection, secrets, traversal, and resource limits.
- Scope: is this a diff, a whole file, or pasted text? Did you cover the whole target?
- Tests: would a bug make a test fail for the right reason?
- Single file/text: are callers, public API, and unedited branches covered?
