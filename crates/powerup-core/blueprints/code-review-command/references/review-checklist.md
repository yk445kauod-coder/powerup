# Review checklist

Read the diff twice: once for intent, once for failure modes. The second pass is
where most review value lives.

## 1. Contract

- Does the public API keep its promise?
- Are errors distinguishable from empty results?
- Do serialized fields stay compatible with old readers?
- Are defaults safe when configuration is missing?

## 2. State and concurrency

- Is every state transition reachable and reversible where required?
- Can two requests interleave and observe a half-written state?
- Is cancellation handled, or does it leak a task, lock, or connection?
- Are retries idempotent?

## 3. Data

- Can input be empty, enormous, malformed, or hostile?
- Are paths resolved against the right root?
- Are numbers checked for overflow, precision, and units?
- Is sensitive data logged, stored, or returned by accident?

## 4. Failure behavior

- What happens when the dependency is slow, unavailable, or returns garbage?
- Does the error reach the user with enough context to act?
- Is partial output marked as partial?
- Is cleanup guaranteed on every exit path?

## 5. Tests

- Does the test fail before the fix and pass after it?
- Is the test asserting behavior or an implementation detail?
- Are boundary cases covered without making the suite brittle?
- Does an integration path prove the pieces work together?

## 6. Operability

- Is the change observable in logs, metrics, or output?
- Can it be rolled back without data loss?
- Does it change resource use in a way an operator must know?
- Is documentation updated where behavior changed?

## Finding shape

```text
path:line | blocker | unauthenticated path reaches admin handler | request is routed before auth middleware | move handler behind auth guard and add a regression test
```

A preference without a failure mode is a nit. Say it is a nit or leave it out.
